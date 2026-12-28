// ===========================================================================
// LAYER 1: Module Core Logic — ipa_client
// Source: qcom/opensource/dataipa/drivers/platform/msm/ipa/ipa_v3/ipa_client.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa3_reset_gsi_channel: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa3_reset_gsi_channel ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa3_reset_gsi_event_ring: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa3_reset_gsi_event_ring ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa3_smmu_map_peer_reg: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa3_smmu_map_peer_reg ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa3_smmu_map_peer_buff: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa3_smmu_map_peer_buff ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa3_register_client_callback: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa3_register_client_callback ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa3_deregister_client_callback: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa3_deregister_client_callback ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa3_request_gsi_channel: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa3_request_gsi_channel ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa3_set_usb_max_packet_size: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa3_set_usb_max_packet_size ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa3_xdci_connect: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa3_xdci_connect ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa3_xdci_start: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa3_xdci_start ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa3_xdci_ep_delay_rm: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa3_xdci_ep_delay_rm ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa3_xdci_disconnect: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa3_xdci_disconnect ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa3_release_gsi_channel: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa3_release_gsi_channel ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa3_xdci_suspend: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa3_xdci_suspend ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa3_start_gsi_channel: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa3_start_gsi_channel ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa3_xdci_resume: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa3_xdci_resume ; .previous");

// source line 37
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_enable_data_path(mut clnt_hdl: u32) -> i32 {
    let mut ep: *mut ipa3_ep_context = (((((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((clnt_hdl) as isize))) as *mut ipa3_ep_context);
    let mut holb_cfg: ipa_ep_cfg_holb = core::mem::zeroed::<ipa_ep_cfg_holb>();
    let mut ep_cfg_ctrl: ipa_ep_cfg_ctrl = core::mem::zeroed::<ipa_ep_cfg_ctrl>();
    let mut res: i32 = (0 as i32);
    let mut rsrc_grp: ipahal_reg_endp_init_rsrc_grp = core::mem::zeroed::<ipahal_reg_endp_init_rsrc_grp>();
    memset((((((&raw mut (rsrc_grp))) as *mut ipahal_reg_endp_init_rsrc_grp)) as *mut core::ffi::c_void), (0 as i32), (4u64));
    (rsrc_grp).rsrc_grp = ((ipa_get_ep_group((*(ep)).client)) as u32);
    if (((rsrc_grp).rsrc_grp) == (((((1 as i32)).wrapping_neg()) as u32))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d invalid group for client %d\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_data_path\0".as_ptr()) as *const u8), (49 as i32), (*(ep)).client) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d invalid group for client %d\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_data_path\0".as_ptr()) as *const u8), (49 as i32), (*(ep)).client);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d invalid group for client %d\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_data_path\0".as_ptr()) as *const u8), (49 as i32), (*(ep)).client);
                    }
                }
            }
        }
        { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipa_client_57();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
        return ((14 as i32)).wrapping_neg();
    }
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Setting group %d for pipe %d\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_data_path\0".as_ptr()) as *const u8), (55 as i32), (rsrc_grp).rsrc_grp, clnt_hdl);
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Setting group %d for pipe %d\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_data_path\0".as_ptr()) as *const u8), (55 as i32), (rsrc_grp).rsrc_grp, clnt_hdl);
                }
            }
        }
    }
    ipahal_write_reg_n_fields((((62 as i32)) as u32), clnt_hdl, (((((&raw mut (rsrc_grp))) as *mut ipahal_reg_endp_init_rsrc_grp)) as *const core::ffi::c_void));
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Enabling data path\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_data_path\0".as_ptr()) as *const u8), (59 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Enabling data path\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_data_path\0".as_ptr()) as *const u8), (59 as i32));
                }
            }
        }
    }
    if (((((*(ep)).client) < ((((134 as i32)) as u32)))) && ((((((*(ep)).client) & ((((1 as i32)) as u32)))) == ((((1 as i32)) as u32))))) {
        memset((((((&raw mut (holb_cfg))) as *mut ipa_ep_cfg_holb)) as *mut core::ffi::c_void), (0 as i32), (16u64));
        if (((((((((*(ep)).client) == ((((27 as i32)) as u32)))) || ((((*(ep)).client) == ((((125 as i32)) as u32)))))) || ((((*(ep)).client) == ((((81 as i32)) as u32)))))) || ((((*(ep)).client) == ((((107 as i32)) as u32))))) {
            (holb_cfg).en = (((1 as i32)) as u16);
            (holb_cfg).tmr_val = (0 as u32);
        } else {
            if (((((*(ipa3_ctx)).ipa_hw_type) == ((((20 as i32)) as u32)))) && ((((((((*(ep)).client) == ((((11 as i32)) as u32)))) || ((((*(ep)).client) == ((((13 as i32)) as u32)))))) || ((((*(ep)).client) == ((((19 as i32)) as u32))))))) {
                (holb_cfg).en = (((1 as i32)) as u16);
                (holb_cfg).tmr_val = (((31 as i32)) as u32);
            } else {
                if (((((((*(ipa3_ctx)).ipa_hw_type) >= ((((22 as i32)) as u32)))) && ((((*(ipa3_ctx)).platform_type) == ((((2 as i32)) as u32)))))) && ((((*(ep)).client) == ((((19 as i32)) as u32))))) {
                    (holb_cfg).en = (((1 as i32)) as u16);
                    (holb_cfg).tmr_val = (((31 as i32)) as u32);
                } else {
                    if (((((*(ipa3_ctx)).ipa_hw_type) == ((((17 as i32)) as u32)))) && ((((*(ep)).client) == ((((19 as i32)) as u32))))) {
                        (holb_cfg).tmr_val = (((31 as i32)) as u32);
                        (holb_cfg).en = (((1 as i32)) as u16);
                    } else {
                        if (((((*(ipa3_ctx)).ipa_hw_type) >= ((((23 as i32)) as u32)))) && ((((((*(ep)).client) == ((((19 as i32)) as u32)))) || ((((*(ep)).client) == ((((35 as i32)) as u32))))))) {
                            (holb_cfg).tmr_val = (((31 as i32)) as u32);
                            (holb_cfg).en = (((1 as i32)) as u16);
                        } else {
                            if (((((*(ipa3_ctx)).ipa_hw_type) >= ((((24 as i32)) as u32)))) && ((((*(ep)).client) == ((((95 as i32)) as u32))))) {
                                (holb_cfg).tmr_val = (((31 as i32)) as u32);
                                (holb_cfg).en = (((1 as i32)) as u16);
                            } else {
                                (holb_cfg).en = (0 as u16);
                                (holb_cfg).tmr_val = (0 as u32);
                            }
                        }
                    }
                }
            }
        }
        res = ipa3_cfg_ep_holb(clnt_hdl, (((((&raw mut (holb_cfg))) as *mut ipa_ep_cfg_holb)) as *const ipa_ep_cfg_holb));
    }
    if (((*(ipa3_ctx)).ipa_hw_type) < ((((14 as i32)) as u32))) {
        if (((((((*(ep)).client) < ((((134 as i32)) as u32)))) && ((((((*(ep)).client) & ((((1 as i32)) as u32)))) == ((((1 as i32)) as u32)))))) && (((((((((*(ep)).keep_ipa_awake) as i32)) != 0) || (((((*((((&raw mut (*(ipa3_ctx)).resume_on_connect)) as *mut bool)).wrapping_offset(((*(ep)).client) as isize))) as i32)) != 0))) || ((!(ipa3_should_pipe_be_suspended((*(ep)).client))))))) {
            memset((((((&raw mut (ep_cfg_ctrl))) as *mut ipa_ep_cfg_ctrl)) as *mut core::ffi::c_void), (0 as i32), (2u64));
            (ep_cfg_ctrl).ipa_ep_suspend = ((0 as i32)) != 0;
            res = ipa_cfg_ep_ctrl(clnt_hdl, (((((&raw mut (ep_cfg_ctrl))) as *mut ipa_ep_cfg_ctrl)) as *const ipa_ep_cfg_ctrl));
        }
    }
    return res;
}

// source line 119
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_disable_data_path(mut clnt_hdl: u32) -> i32 {
    let mut ep: *mut ipa3_ep_context = (((((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((clnt_hdl) as isize))) as *mut ipa3_ep_context);
    let mut holb_cfg: ipa_ep_cfg_holb = core::mem::zeroed::<ipa_ep_cfg_holb>();
    let mut ep_cfg_ctrl: ipa_ep_cfg_ctrl = core::mem::zeroed::<ipa_ep_cfg_ctrl>();
    let mut ep_aggr: ipa_ep_cfg_aggr = core::mem::zeroed::<ipa_ep_cfg_aggr>();
    let mut res: i32 = (0 as i32);
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Disabling data path\n\0".as_ptr()) as *const u8), ((b"ipa3_disable_data_path\0".as_ptr()) as *const u8), (127 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Disabling data path\n\0".as_ptr()) as *const u8), ((b"ipa3_disable_data_path\0".as_ptr()) as *const u8), (127 as i32));
                }
            }
        }
    }
    if (((((*(ep)).client) < ((((134 as i32)) as u32)))) && ((((((*(ep)).client) & ((((1 as i32)) as u32)))) == ((((1 as i32)) as u32))))) {
        if ((((((*(ipa3_ctx)).apply_rg10_wa) as i32)) != 0) && ((ipa3_uc_state_check()) != 0)) {
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d uC is not loaded yet, waiting...\n\0".as_ptr()) as *const u8), ((b"ipa3_disable_data_path\0".as_ptr()) as *const u8), (134 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d uC is not loaded yet, waiting...\n\0".as_ptr()) as *const u8), ((b"ipa3_disable_data_path\0".as_ptr()) as *const u8), (134 as i32));
                        }
                    }
                }
            }
            res = ((wait_for_completion_timeout((((&raw mut (*(ipa3_ctx)).uc_loaded_completion_obj)) as *mut completion), (((18000 as i32)) as u64))) as i32);
            if ((res) == ((0 as i32))) {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d timeout waiting for uC load\n\0".as_ptr()) as *const u8), ((b"ipa3_disable_data_path\0".as_ptr()) as *const u8), (139 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d timeout waiting for uC load\n\0".as_ptr()) as *const u8), ((b"ipa3_disable_data_path\0".as_ptr()) as *const u8), (139 as i32));
                        }
                    }
                }
            }
        }
        memset((((((&raw mut (holb_cfg))) as *mut ipa_ep_cfg_holb)) as *mut core::ffi::c_void), (0 as i32), (16u64));
        (holb_cfg).en = (((1 as i32)) as u16);
        (holb_cfg).tmr_val = (0 as u32);
        res = ipa3_cfg_ep_holb(clnt_hdl, (((((&raw mut (holb_cfg))) as *mut ipa_ep_cfg_holb)) as *const ipa_ep_cfg_holb));
    }
    if (((*(ipa3_ctx)).ipa_hw_type) < ((((14 as i32)) as u32))) {
        if (((((*(ep)).client) < ((((134 as i32)) as u32)))) && ((((((*(ep)).client) & ((((1 as i32)) as u32)))) == ((((1 as i32)) as u32))))) {
            memset((((((&raw mut (ep_cfg_ctrl))) as *mut ipa_ep_cfg_ctrl)) as *mut core::ffi::c_void), (0 as i32), (2u64));
            (ep_cfg_ctrl).ipa_ep_suspend = ((1 as i32)) != 0;
            res = ipa_cfg_ep_ctrl(clnt_hdl, (((((&raw mut (ep_cfg_ctrl))) as *mut ipa_ep_cfg_ctrl)) as *const ipa_ep_cfg_ctrl));
        }
        udelay((((100 as i32)) as u64));
        ipahal_read_reg_n_fields((((43 as i32)) as u32), clnt_hdl, (((((&raw mut (ep_aggr))) as *mut ipa_ep_cfg_aggr)) as *mut core::ffi::c_void));
        if ((ep_aggr).aggr_en) != 0 {
            res = ipa3_tag_aggr_force_close(((clnt_hdl) as i32));
            if (res) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d tag process timeout client:%d err:%d\n\0".as_ptr()) as *const u8), ((b"ipa3_disable_data_path\0".as_ptr()) as *const u8), (167 as i32), clnt_hdl, res) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d tag process timeout client:%d err:%d\n\0".as_ptr()) as *const u8), ((b"ipa3_disable_data_path\0".as_ptr()) as *const u8), (167 as i32), clnt_hdl, res);
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d tag process timeout client:%d err:%d\n\0".as_ptr()) as *const u8), ((b"ipa3_disable_data_path\0".as_ptr()) as *const u8), (167 as i32), clnt_hdl, res);
                            }
                        }
                    }
                }
                ipa_assert();
            }
        }
    }
    return res;
}

// source line 176
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_reset_gsi_channel(mut clnt_hdl: u32) -> i32 {
    let mut ep: *mut ipa3_ep_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_ep_context);
    let mut result: i32 = 0 as i32;
    let mut gsi_res: u32 = 0 as u32;
    let mut undo_aggr_value: bool = false;
    let mut fields: ipahal_reg_clkon_cfg = core::mem::zeroed::<ipahal_reg_clkon_cfg>();
    let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut log_info__1: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut log_info__2: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    '__lbl_reset_chan_fail: {
        result = ((14 as i32)).wrapping_neg();
        undo_aggr_value = ((0 as i32)) != 0;
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d entry\n\0".as_ptr()) as *const u8), ((b"ipa3_reset_gsi_channel\0".as_ptr()) as *const u8), (184 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d entry\n\0".as_ptr()) as *const u8), ((b"ipa3_reset_gsi_channel\0".as_ptr()) as *const u8), (184 as i32));
                    }
                }
            }
        }
        if ((((clnt_hdl) >= ((*(ipa3_ctx)).ipa_num_pipes))) || (((((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((clnt_hdl) as isize))).valid) == ((0 as i32))))) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d Bad parameter\n\0".as_ptr()) as *const u8), ((b"ipa3_reset_gsi_channel\0".as_ptr()) as *const u8), (187 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Bad parameter\n\0".as_ptr()) as *const u8), ((b"ipa3_reset_gsi_channel\0".as_ptr()) as *const u8), (187 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Bad parameter\n\0".as_ptr()) as *const u8), ((b"ipa3_reset_gsi_channel\0".as_ptr()) as *const u8), (187 as i32));
                        }
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        ep = (((((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((clnt_hdl) as isize))) as *mut ipa3_ep_context);
        if (!((*(ep)).keep_ipa_awake)) {
            (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *mut u8) });
            (log_info).line = (194 as i32);
            (log_info).r#type = (0 as u32);
            (log_info).id_string = (if ((((ipa3_get_client_mapping(((clnt_hdl) as i32))) < ((0 as u32)))) || (((ipa3_get_client_mapping(((clnt_hdl) as i32))) >= ((((134 as i32)) as u32))))) { ((b"Invalid Client\0".as_ptr()) as *const u8) } else { (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((ipa3_get_client_mapping(((clnt_hdl) as i32))) as isize)) });
            ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
        }
        if (((*(ipa3_ctx)).ipa_hw_type) >= ((((14 as i32)) as u32))) {
            if (((((((*(ep)).cfg).aggr).aggr) == ((0 as u32)))) && ((((((*(ep)).cfg).aggr).aggr_en) != ((0 as u32))))) {
                ipahal_read_reg_fields((((99 as i32)) as u32), (((((&raw mut (fields))) as *mut ipahal_reg_clkon_cfg)) as *mut core::ffi::c_void));
                if (fields).open_aggr_wrapper {
                    undo_aggr_value = ((1 as i32)) != 0;
                    (fields).open_aggr_wrapper = ((0 as i32)) != 0;
                    ipahal_write_reg_fields((((99 as i32)) as u32), (((((&raw mut (fields))) as *mut ipahal_reg_clkon_cfg)) as *const core::ffi::c_void));
                }
            }
        }
        usleep_range((((1010 as i32)) as u64), (((1050 as i32)) as u64));
        gsi_res = ((gsi_reset_channel((*(ep)).gsi_chan_hdl)) as u32);
        if ((gsi_res) != ((0 as u32))) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d Error resetting channel: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_reset_gsi_channel\0".as_ptr()) as *const u8), (222 as i32), gsi_res) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Error resetting channel: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_reset_gsi_channel\0".as_ptr()) as *const u8), (222 as i32), gsi_res);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Error resetting channel: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_reset_gsi_channel\0".as_ptr()) as *const u8), (222 as i32), gsi_res);
                        }
                    }
                }
            }
            result = ((14 as i32)).wrapping_neg();
            break '__lbl_reset_chan_fail;
        }
        if undo_aggr_value {
            (fields).open_aggr_wrapper = ((0 as i32)) != 0;
            ipahal_write_reg_fields((((99 as i32)) as u32), (((((&raw mut (fields))) as *mut ipahal_reg_clkon_cfg)) as *const core::ffi::c_void));
        }
        if (!((*(ep)).keep_ipa_awake)) {
            (log_info__1).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *mut u8) });
            (log_info__1).line = (234 as i32);
            (log_info__1).r#type = (0 as u32);
            (log_info__1).id_string = (if ((((ipa3_get_client_mapping(((clnt_hdl) as i32))) < ((0 as u32)))) || (((ipa3_get_client_mapping(((clnt_hdl) as i32))) >= ((((134 as i32)) as u32))))) { ((b"Invalid Client\0".as_ptr()) as *const u8) } else { (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((ipa3_get_client_mapping(((clnt_hdl) as i32))) as isize)) });
            ipa3_dec_client_disable_clks((((&raw mut (log_info__1))) as *mut ipa_active_client_logging_info));
        }
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa3_reset_gsi_channel\0".as_ptr()) as *const u8), (236 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa3_reset_gsi_channel\0".as_ptr()) as *const u8), (236 as i32));
                    }
                }
            }
        }
        return (0 as i32);
    } // label: reset_chan_fail
    if undo_aggr_value {
        (fields).open_aggr_wrapper = ((0 as i32)) != 0;
        ipahal_write_reg_fields((((99 as i32)) as u32), (((((&raw mut (fields))) as *mut ipahal_reg_clkon_cfg)) as *const core::ffi::c_void));
    }
    if (!((*(ep)).keep_ipa_awake)) {
        (log_info__2).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *mut u8) });
        (log_info__2).line = (247 as i32);
        (log_info__2).r#type = (0 as u32);
        (log_info__2).id_string = (if ((((ipa3_get_client_mapping(((clnt_hdl) as i32))) < ((0 as u32)))) || (((ipa3_get_client_mapping(((clnt_hdl) as i32))) >= ((((134 as i32)) as u32))))) { ((b"Invalid Client\0".as_ptr()) as *const u8) } else { (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((ipa3_get_client_mapping(((clnt_hdl) as i32))) as isize)) });
        ipa3_dec_client_disable_clks((((&raw mut (log_info__2))) as *mut ipa_active_client_logging_info));
    }
    return result;
    0 as i32
}

// source line 252
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_reset_gsi_event_ring(mut clnt_hdl: u32) -> i32 {
    let mut ep: *mut ipa3_ep_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_ep_context);
    let mut result: i32 = 0 as i32;
    let mut gsi_res: u32 = 0 as u32;
    let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut log_info__1: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut log_info__2: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    '__lbl_reset_evt_fail: {
        result = ((14 as i32)).wrapping_neg();
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d entry\n\0".as_ptr()) as *const u8), ((b"ipa3_reset_gsi_event_ring\0".as_ptr()) as *const u8), (258 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d entry\n\0".as_ptr()) as *const u8), ((b"ipa3_reset_gsi_event_ring\0".as_ptr()) as *const u8), (258 as i32));
                    }
                }
            }
        }
        if ((((clnt_hdl) >= ((*(ipa3_ctx)).ipa_num_pipes))) || (((((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((clnt_hdl) as isize))).valid) == ((0 as i32))))) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d Bad parameter.\n\0".as_ptr()) as *const u8), ((b"ipa3_reset_gsi_event_ring\0".as_ptr()) as *const u8), (261 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Bad parameter.\n\0".as_ptr()) as *const u8), ((b"ipa3_reset_gsi_event_ring\0".as_ptr()) as *const u8), (261 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Bad parameter.\n\0".as_ptr()) as *const u8), ((b"ipa3_reset_gsi_event_ring\0".as_ptr()) as *const u8), (261 as i32));
                        }
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        ep = (((((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((clnt_hdl) as isize))) as *mut ipa3_ep_context);
        if (!((*(ep)).keep_ipa_awake)) {
            (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *mut u8) });
            (log_info).line = (268 as i32);
            (log_info).r#type = (0 as u32);
            (log_info).id_string = (if ((((ipa3_get_client_mapping(((clnt_hdl) as i32))) < ((0 as u32)))) || (((ipa3_get_client_mapping(((clnt_hdl) as i32))) >= ((((134 as i32)) as u32))))) { ((b"Invalid Client\0".as_ptr()) as *const u8) } else { (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((ipa3_get_client_mapping(((clnt_hdl) as i32))) as isize)) });
            ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
        }
        gsi_res = ((gsi_reset_evt_ring((*(ep)).gsi_evt_ring_hdl)) as u32);
        if ((gsi_res) != ((0 as u32))) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d Error resetting event: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_reset_gsi_event_ring\0".as_ptr()) as *const u8), (272 as i32), gsi_res) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Error resetting event: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_reset_gsi_event_ring\0".as_ptr()) as *const u8), (272 as i32), gsi_res);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Error resetting event: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_reset_gsi_event_ring\0".as_ptr()) as *const u8), (272 as i32), gsi_res);
                        }
                    }
                }
            }
            result = ((14 as i32)).wrapping_neg();
            break '__lbl_reset_evt_fail;
        }
        if (!((*(ep)).keep_ipa_awake)) {
            (log_info__1).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *mut u8) });
            (log_info__1).line = (278 as i32);
            (log_info__1).r#type = (0 as u32);
            (log_info__1).id_string = (if ((((ipa3_get_client_mapping(((clnt_hdl) as i32))) < ((0 as u32)))) || (((ipa3_get_client_mapping(((clnt_hdl) as i32))) >= ((((134 as i32)) as u32))))) { ((b"Invalid Client\0".as_ptr()) as *const u8) } else { (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((ipa3_get_client_mapping(((clnt_hdl) as i32))) as isize)) });
            ipa3_dec_client_disable_clks((((&raw mut (log_info__1))) as *mut ipa_active_client_logging_info));
        }
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa3_reset_gsi_event_ring\0".as_ptr()) as *const u8), (280 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa3_reset_gsi_event_ring\0".as_ptr()) as *const u8), (280 as i32));
                    }
                }
            }
        }
        return (0 as i32);
    } // label: reset_evt_fail
    if (!((*(ep)).keep_ipa_awake)) {
        (log_info__2).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *mut u8) });
        (log_info__2).line = (285 as i32);
        (log_info__2).r#type = (0 as u32);
        (log_info__2).id_string = (if ((((ipa3_get_client_mapping(((clnt_hdl) as i32))) < ((0 as u32)))) || (((ipa3_get_client_mapping(((clnt_hdl) as i32))) >= ((((134 as i32)) as u32))))) { ((b"Invalid Client\0".as_ptr()) as *const u8) } else { (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((ipa3_get_client_mapping(((clnt_hdl) as i32))) as isize)) });
        ipa3_dec_client_disable_clks((((&raw mut (log_info__2))) as *mut ipa_active_client_logging_info));
    }
    return result;
    0 as i32
}

// source line 290
unsafe extern "C" fn ipa3_is_legal_params(mut params: *mut ipa_request_gsi_channel_params) -> bool {
    if (((*(params)).client) >= ((((134 as i32)) as u32))) {
        return ((0 as i32)) != 0;
    } else {
        return ((1 as i32)) != 0;
    }
    false
}

// source line 298
unsafe extern "C" fn ipa3_start_gsi_debug_monitor(mut clnt_hdl: u32) {
    let mut gsi_info: *mut IpaHwOffloadStatsAllocCmdData_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut IpaHwOffloadStatsAllocCmdData_t);
    let mut ep: *mut ipa3_ep_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_ep_context);
    let mut client_type: u32 = 0 as u32;
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d entry\n\0".as_ptr()) as *const u8), ((b"ipa3_start_gsi_debug_monitor\0".as_ptr()) as *const u8), (304 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d entry\n\0".as_ptr()) as *const u8), ((b"ipa3_start_gsi_debug_monitor\0".as_ptr()) as *const u8), (304 as i32));
                }
            }
        }
    }
    if ((((clnt_hdl) >= ((*(ipa3_ctx)).ipa_num_pipes))) || (((((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((clnt_hdl) as isize))).valid) == ((0 as i32))))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d Bad parameters.\n\0".as_ptr()) as *const u8), ((b"ipa3_start_gsi_debug_monitor\0".as_ptr()) as *const u8), (307 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Bad parameters.\n\0".as_ptr()) as *const u8), ((b"ipa3_start_gsi_debug_monitor\0".as_ptr()) as *const u8), (307 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Bad parameters.\n\0".as_ptr()) as *const u8), ((b"ipa3_start_gsi_debug_monitor\0".as_ptr()) as *const u8), (307 as i32));
                    }
                }
            }
        }
        return;
    }
    ep = (((((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((clnt_hdl) as isize))) as *mut ipa3_ep_context);
    client_type = ipa3_get_client_mapping(((clnt_hdl) as i32));
    if (((((((((*(ipa3_ctx)).ipa_hw_type) >= ((((17 as i32)) as u32)))) && ((((*(ipa3_ctx)).ipa_hw_type) != ((((18 as i32)) as u32)))))) && ((((*(ipa3_ctx)).ipa_hw_type) != ((((20 as i32)) as u32)))))) && ((((*(ipa3_ctx)).ipa_hw_type) != ((((23 as i32)) as u32))))) {
        match ((client_type) as i128) {
            96 => '__kf_sw_1: {
                gsi_info = (((((((&raw mut (*(ipa3_ctx)).gsi_info)) as *mut IpaHwOffloadStatsAllocCmdData_t)).wrapping_offset(((6 as i32)) as isize))) as *mut IpaHwOffloadStatsAllocCmdData_t);
                core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (*(gsi_info)).ch_id_info)) as *mut IpaOffloadStatschannel_info)).wrapping_offset(((0 as i32)) as isize))).ch_id)) as *mut u8, (((*(ep)).gsi_chan_hdl) as u8));
                core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (*(gsi_info)).ch_id_info)) as *mut IpaOffloadStatschannel_info)).wrapping_offset(((0 as i32)) as isize))).dir)) as *mut u8, (((1 as i32)) as u8));
                ipa3_uc_debug_stats_alloc((*(gsi_info)));
                break '__kf_sw_1;
            },
            97 => '__kf_sw_1: {
                gsi_info = (((((((&raw mut (*(ipa3_ctx)).gsi_info)) as *mut IpaHwOffloadStatsAllocCmdData_t)).wrapping_offset(((6 as i32)) as isize))) as *mut IpaHwOffloadStatsAllocCmdData_t);
                core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (*(gsi_info)).ch_id_info)) as *mut IpaOffloadStatschannel_info)).wrapping_offset(((1 as i32)) as isize))).ch_id)) as *mut u8, (((*(ep)).gsi_chan_hdl) as u8));
                core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (*(gsi_info)).ch_id_info)) as *mut IpaOffloadStatschannel_info)).wrapping_offset(((1 as i32)) as isize))).dir)) as *mut u8, (0 as u8));
                ipa3_uc_debug_stats_alloc((*(gsi_info)));
                break '__kf_sw_1;
            },
            98 => '__kf_sw_1: {
                gsi_info = (((((((&raw mut (*(ipa3_ctx)).gsi_info)) as *mut IpaHwOffloadStatsAllocCmdData_t)).wrapping_offset(((6 as i32)) as isize))) as *mut IpaHwOffloadStatsAllocCmdData_t);
                core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (*(gsi_info)).ch_id_info)) as *mut IpaOffloadStatschannel_info)).wrapping_offset(((2 as i32)) as isize))).ch_id)) as *mut u8, (((*(ep)).gsi_chan_hdl) as u8));
                core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (*(gsi_info)).ch_id_info)) as *mut IpaOffloadStatschannel_info)).wrapping_offset(((2 as i32)) as isize))).dir)) as *mut u8, (((1 as i32)) as u8));
                ipa3_uc_debug_stats_alloc((*(gsi_info)));
                break '__kf_sw_1;
            },
            99 => '__kf_sw_1: {
                gsi_info = (((((((&raw mut (*(ipa3_ctx)).gsi_info)) as *mut IpaHwOffloadStatsAllocCmdData_t)).wrapping_offset(((6 as i32)) as isize))) as *mut IpaHwOffloadStatsAllocCmdData_t);
                core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (*(gsi_info)).ch_id_info)) as *mut IpaOffloadStatschannel_info)).wrapping_offset(((3 as i32)) as isize))).ch_id)) as *mut u8, (((*(ep)).gsi_chan_hdl) as u8));
                core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (*(gsi_info)).ch_id_info)) as *mut IpaOffloadStatschannel_info)).wrapping_offset(((3 as i32)) as isize))).dir)) as *mut u8, (0 as u8));
                ipa3_uc_debug_stats_alloc((*(gsi_info)));
                break '__kf_sw_1;
            },
            18 => '__kf_sw_1: {
                gsi_info = (((((((&raw mut (*(ipa3_ctx)).gsi_info)) as *mut IpaHwOffloadStatsAllocCmdData_t)).wrapping_offset(((7 as i32)) as isize))) as *mut IpaHwOffloadStatsAllocCmdData_t);
                core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (*(gsi_info)).ch_id_info)) as *mut IpaOffloadStatschannel_info)).wrapping_offset(((0 as i32)) as isize))).ch_id)) as *mut u8, (((*(ep)).gsi_chan_hdl) as u8));
                core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (*(gsi_info)).ch_id_info)) as *mut IpaOffloadStatschannel_info)).wrapping_offset(((0 as i32)) as isize))).dir)) as *mut u8, (((1 as i32)) as u8));
                ipa3_uc_debug_stats_alloc((*(gsi_info)));
                break '__kf_sw_1;
            },
            19 => '__kf_sw_1: {
                gsi_info = (((((((&raw mut (*(ipa3_ctx)).gsi_info)) as *mut IpaHwOffloadStatsAllocCmdData_t)).wrapping_offset(((7 as i32)) as isize))) as *mut IpaHwOffloadStatsAllocCmdData_t);
                core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (*(gsi_info)).ch_id_info)) as *mut IpaOffloadStatschannel_info)).wrapping_offset(((1 as i32)) as isize))).ch_id)) as *mut u8, (((*(ep)).gsi_chan_hdl) as u8));
                core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (*(gsi_info)).ch_id_info)) as *mut IpaOffloadStatschannel_info)).wrapping_offset(((1 as i32)) as isize))).dir)) as *mut u8, (0 as u8));
                ipa3_uc_debug_stats_alloc((*(gsi_info)));
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                {
                    (0 as i32);
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d client_type %d not supported\n\0".as_ptr()) as *const u8), ((b"ipa3_start_gsi_debug_monitor\0".as_ptr()) as *const u8), (358 as i32), client_type);
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d client_type %d not supported\n\0".as_ptr()) as *const u8), ((b"ipa3_start_gsi_debug_monitor\0".as_ptr()) as *const u8), (358 as i32), client_type);
                            }
                        }
                    }
                }
            },
        }
    }
}

// source line 363
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_smmu_map_peer_reg(mut phys_addr: u64, mut map: bool, mut cb_type: u32) -> i32 {
    let mut smmu_domain: *mut iommu_domain = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iommu_domain);
    let mut res: i32 = 0 as i32;
    if (!(((((cb_type) >= ((0 as u32)))) && (((cb_type) < ((((7 as i32)) as u32))))))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d invalid cb_type\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_peer_reg\0".as_ptr()) as *const u8), (370 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d invalid cb_type\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_peer_reg\0".as_ptr()) as *const u8), (370 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d invalid cb_type\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_peer_reg\0".as_ptr()) as *const u8), (370 as i32));
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (*((((&raw mut (*(ipa3_ctx)).s1_bypass_arr)) as *mut bool)).wrapping_offset((cb_type) as isize)) {
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d CB# %d is set to s1 bypass\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_peer_reg\0".as_ptr()) as *const u8), (375 as i32), cb_type);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d CB# %d is set to s1 bypass\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_peer_reg\0".as_ptr()) as *const u8), (375 as i32), cb_type);
                    }
                }
            }
        }
        return (0 as i32);
    }
    smmu_domain = ipa3_get_smmu_domain_by_type(cb_type);
    if (!(!(smmu_domain).is_null())) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d invalid smmu domain\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_peer_reg\0".as_ptr()) as *const u8), (381 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d invalid smmu domain\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_peer_reg\0".as_ptr()) as *const u8), (381 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d invalid smmu domain\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_peer_reg\0".as_ptr()) as *const u8), (381 as i32));
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if map {
        res = ipa3_iommu_map(smmu_domain, phys_addr, phys_addr, (4096 as u64), (19 as i32));
    } else {
        res = ((iommu_unmap(smmu_domain, phys_addr, (4096 as u64))) as i32);
        res = ((((((res) as u64)) != ((4096 as u64)))) as i32);
    }
    if (res) != 0 {
        {
            { {
}
_printk(((b"\x013ipa %s:%d Fail to %s reg 0x%pa\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_peer_reg\0".as_ptr()) as *const u8), (394 as i32), (if (((map) as i32)) != 0 { ((b"map\0".as_ptr()) as *mut u8) } else { ((b"unmap\0".as_ptr()) as *mut u8) }), (((&raw mut (phys_addr))) as *mut u64)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Fail to %s reg 0x%pa\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_peer_reg\0".as_ptr()) as *const u8), (394 as i32), (if (((map) as i32)) != 0 { ((b"map\0".as_ptr()) as *mut u8) } else { ((b"unmap\0".as_ptr()) as *mut u8) }), (((&raw mut (phys_addr))) as *mut u64));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Fail to %s reg 0x%pa\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_peer_reg\0".as_ptr()) as *const u8), (394 as i32), (if (((map) as i32)) != 0 { ((b"map\0".as_ptr()) as *mut u8) } else { ((b"unmap\0".as_ptr()) as *mut u8) }), (((&raw mut (phys_addr))) as *mut u64));
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Peer reg 0x%pa %s\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_peer_reg\0".as_ptr()) as *const u8), (398 as i32), (((&raw mut (phys_addr))) as *mut u64), (if (((map) as i32)) != 0 { ((b"map\0".as_ptr()) as *mut u8) } else { ((b"unmap\0".as_ptr()) as *mut u8) }));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Peer reg 0x%pa %s\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_peer_reg\0".as_ptr()) as *const u8), (398 as i32), (((&raw mut (phys_addr))) as *mut u64), (if (((map) as i32)) != 0 { ((b"map\0".as_ptr()) as *mut u8) } else { ((b"unmap\0".as_ptr()) as *mut u8) }));
                }
            }
        }
    }
    return (0 as i32);
}

// source line 404
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_smmu_map_peer_buff(mut iova: u64, mut size: u32, mut map: bool, mut sgt: *mut sg_table, mut cb_type: u32) -> i32 {
    let mut smmu_domain: *mut iommu_domain = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iommu_domain);
    let mut res: i32 = 0 as i32;
    let mut ret: i32 = (0 as i32);
    let mut phys: u64 = 0 as u64;
    let mut va: u64 = 0 as u64;
    let mut sg: *mut scatterlist = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scatterlist);
    let mut count: i32 = (0 as i32);
    let mut len: u64 = 0 as u64;
    let mut i: i32 = 0 as i32;
    let mut page: *mut page = (core::ptr::null_mut::<core::ffi::c_void>() as *mut page);
    if (!(((((cb_type) >= ((0 as u32)))) && (((cb_type) < ((((7 as i32)) as u32))))))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d invalid cb_type\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_peer_buff\0".as_ptr()) as *const u8), (418 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d invalid cb_type\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_peer_buff\0".as_ptr()) as *const u8), (418 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d invalid cb_type\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_peer_buff\0".as_ptr()) as *const u8), (418 as i32));
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (*((((&raw mut (*(ipa3_ctx)).s1_bypass_arr)) as *mut bool)).wrapping_offset((cb_type) as isize)) {
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d CB# %d is set to s1 bypass\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_peer_buff\0".as_ptr()) as *const u8), (423 as i32), cb_type);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d CB# %d is set to s1 bypass\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_peer_buff\0".as_ptr()) as *const u8), (423 as i32), cb_type);
                    }
                }
            }
        }
        return (0 as i32);
    }
    smmu_domain = ipa3_get_smmu_domain_by_type(cb_type);
    if (!(!(smmu_domain).is_null())) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d invalid smmu domain\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_peer_buff\0".as_ptr()) as *const u8), (429 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d invalid smmu domain\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_peer_buff\0".as_ptr()) as *const u8), (429 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d invalid smmu domain\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_peer_buff\0".as_ptr()) as *const u8), (429 as i32));
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if map {
        if ((sgt) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table))) {
            va = { let mut __x: u64 = iova;
((__x).wrapping_sub({ let __a: u64 = __x; let __b: u64 = (4096 as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b })) };
            {
                { { let __v: i32 = (0 as i32); i = __v; __v }; { let __v: *mut scatterlist = (*(sgt)).sgl; sg = __v; __v } };
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; { let __v: *mut scatterlist = sg_next(sg); sg = __v; __v } }; }
                    if !(((((i) as u32)) < ((*(sgt)).nents))) { break '__kf_loop_1; }
                    page = sg_page(sg);
                    phys = ((((((((((page) as usize as isize).wrapping_sub((((((18446744068340842496 as u64)) as *mut page)).wrapping_offset(((((memstart_addr) >> (((12 as i32)) as u32))) as isize).wrapping_neg())) as usize as isize)) / (core::mem::size_of::<page>().max(1) as isize))) as i64)) as u64)) << (((12 as i32)) as u32));
                    len = (((((((((*(sg)).offset).wrapping_add((*(sg)).length))).wrapping_add((4095 as u32)))) & ((!((4095 as u32)))))) as u64);
                    res = ipa3_iommu_map(smmu_domain, va, phys, len, (3 as i32));
                    if (res) != 0 {
                        {
                            { {
}
_printk(((b"\x013ipa %s:%d Fail to map pa=%pa, va 0x%lX\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_peer_buff\0".as_ptr()) as *const u8), (450 as i32), (((&raw mut (phys))) as *mut u64), va) };
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Fail to map pa=%pa, va 0x%lX\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_peer_buff\0".as_ptr()) as *const u8), (450 as i32), (((&raw mut (phys))) as *mut u64), va);
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Fail to map pa=%pa, va 0x%lX\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_peer_buff\0".as_ptr()) as *const u8), (450 as i32), (((&raw mut (phys))) as *mut u64), va);
                                    }
                                }
                            }
                        }
                        return ((22 as i32)).wrapping_neg();
                    }
                    { let __old = va; let __nv = __old.wrapping_add(len); va = __nv; __nv };
                    { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
                }
            }
        } else {
            res = ipa3_iommu_map(smmu_domain, { let mut __x: u64 = iova;
((__x).wrapping_sub({ let __a: u64 = __x; let __b: u64 = (4096 as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b })) }, { let mut __x: u64 = iova;
((__x).wrapping_sub({ let __a: u64 = __x; let __b: u64 = (4096 as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b })) }, { let mut __y: u64 = (4096 as u64);
(({ let __a: u64 = ((((((((size) as u64)).wrapping_add(iova))).wrapping_sub({ let mut __x: u64 = iova;
((__x).wrapping_sub({ let __a: u64 = __x; let __b: u64 = (4096 as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b })) }))).wrapping_add(((__y).wrapping_sub((((1 as i32)) as u64))))); let __b: u64 = __y; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(__y)) }, (3 as i32));
            if (res) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d Fail to map 0x%llx\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_peer_buff\0".as_ptr()) as *const u8), (465 as i32), iova) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Fail to map 0x%llx\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_peer_buff\0".as_ptr()) as *const u8), (465 as i32), iova);
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Fail to map 0x%llx\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_peer_buff\0".as_ptr()) as *const u8), (465 as i32), iova);
                            }
                        }
                    }
                }
                return ((22 as i32)).wrapping_neg();
            }
        }
    } else {
        if ((sgt) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table))) {
            va = { let mut __x: u64 = iova;
((__x).wrapping_sub({ let __a: u64 = __x; let __b: u64 = (4096 as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b })) };
            {
                { { let __v: i32 = (0 as i32); i = __v; __v }; { let __v: *mut scatterlist = (*(sgt)).sgl; sg = __v; __v } };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; { let __v: *mut scatterlist = sg_next(sg); sg = __v; __v } }; }
                    if !(((((i) as u32)) < ((*(sgt)).nents))) { break '__kf_loop_2; }
                    page = sg_page(sg);
                    phys = ((((((((((page) as usize as isize).wrapping_sub((((((18446744068340842496 as u64)) as *mut page)).wrapping_offset(((((memstart_addr) >> (((12 as i32)) as u32))) as isize).wrapping_neg())) as usize as isize)) / (core::mem::size_of::<page>().max(1) as isize))) as i64)) as u64)) << (((12 as i32)) as u32));
                    len = (((((((((*(sg)).offset).wrapping_add((*(sg)).length))).wrapping_add((4095 as u32)))) & ((!((4095 as u32)))))) as u64);
                    res = ((iommu_unmap(smmu_domain, va, len)) as i32);
                    if ((((res) as u64)) != (len)) {
                        {
                            { {
}
_printk(((b"\x013ipa %s:%d Fail to unmap pa=%pa, va 0x%lX, res %d\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_peer_buff\0".as_ptr()) as *const u8), (481 as i32), (((&raw mut (phys))) as *mut u64), va, res) };
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Fail to unmap pa=%pa, va 0x%lX, res %d\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_peer_buff\0".as_ptr()) as *const u8), (481 as i32), (((&raw mut (phys))) as *mut u64), va, res);
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Fail to unmap pa=%pa, va 0x%lX, res %d\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_peer_buff\0".as_ptr()) as *const u8), (481 as i32), (((&raw mut (phys))) as *mut u64), va, res);
                                    }
                                }
                            }
                        }
                        ret = ((22 as i32)).wrapping_neg();
                    }
                    { let __old = va; let __nv = __old.wrapping_add(len); va = __nv; __nv };
                    { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
                }
            }
        } else {
            res = ((iommu_unmap(smmu_domain, { let mut __x: u64 = iova;
((__x).wrapping_sub({ let __a: u64 = __x; let __b: u64 = (4096 as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b })) }, { let mut __y: u64 = (4096 as u64);
(({ let __a: u64 = ((((((((size) as u64)).wrapping_add(iova))).wrapping_sub({ let mut __x: u64 = iova;
((__x).wrapping_sub({ let __a: u64 = __x; let __b: u64 = (4096 as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b })) }))).wrapping_add(((__y).wrapping_sub((((1 as i32)) as u64))))); let __b: u64 = __y; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(__y)) })) as i32);
            if ((((res) as u64)) != ({ let mut __y: u64 = (4096 as u64);
(({ let __a: u64 = ((((((((size) as u64)).wrapping_add(iova))).wrapping_sub({ let mut __x: u64 = iova;
((__x).wrapping_sub({ let __a: u64 = __x; let __b: u64 = (4096 as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b })) }))).wrapping_add(((__y).wrapping_sub((((1 as i32)) as u64))))); let __b: u64 = __y; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(__y)) })) {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d Fail to unmap 0x%llx\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_peer_buff\0".as_ptr()) as *const u8), (496 as i32), iova) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Fail to unmap 0x%llx\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_peer_buff\0".as_ptr()) as *const u8), (496 as i32), iova);
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Fail to unmap 0x%llx\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_peer_buff\0".as_ptr()) as *const u8), (496 as i32), iova);
                            }
                        }
                    }
                }
                return ((22 as i32)).wrapping_neg();
            }
        }
    }
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Peer buff %s 0x%llx\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_peer_buff\0".as_ptr()) as *const u8), (501 as i32), (if (((map) as i32)) != 0 { ((b"map\0".as_ptr()) as *mut u8) } else { ((b"unmap\0".as_ptr()) as *mut u8) }), iova);
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Peer buff %s 0x%llx\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_peer_buff\0".as_ptr()) as *const u8), (501 as i32), (if (((map) as i32)) != 0 { ((b"map\0".as_ptr()) as *mut u8) } else { ((b"unmap\0".as_ptr()) as *mut u8) }), iova);
                }
            }
        }
    }
    return ret;
}

// source line 506
unsafe extern "C" fn ipa_get_client_cb_type(mut client_type: u32) -> u32 {
    let mut client_cb: u32 = 0 as u32;
    if ((((client_type) == ((((18 as i32)) as u32)))) || (((client_type) == ((((19 as i32)) as u32))))) {
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d USB Client registered\n\0".as_ptr()) as *const u8), ((b"ipa_get_client_cb_type\0".as_ptr()) as *const u8), (513 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d USB Client registered\n\0".as_ptr()) as *const u8), ((b"ipa_get_client_cb_type\0".as_ptr()) as *const u8), (513 as i32));
                    }
                }
            }
        }
        client_cb = (0 as u32);
    } else {
        if ((((client_type) == ((((42 as i32)) as u32)))) || (((client_type) == ((((43 as i32)) as u32))))) {
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d MHI Client registered\n\0".as_ptr()) as *const u8), ((b"ipa_get_client_cb_type\0".as_ptr()) as *const u8), (517 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d MHI Client registered\n\0".as_ptr()) as *const u8), ((b"ipa_get_client_cb_type\0".as_ptr()) as *const u8), (517 as i32));
                        }
                    }
                }
            }
            client_cb = (((1 as i32)) as u32);
        } else {
            {
                { {
}
_printk(((b"\x013ipa %s:%d Invalid IPA client\n\0".as_ptr()) as *const u8), ((b"ipa_get_client_cb_type\0".as_ptr()) as *const u8), (520 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Invalid IPA client\n\0".as_ptr()) as *const u8), ((b"ipa_get_client_cb_type\0".as_ptr()) as *const u8), (520 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Invalid IPA client\n\0".as_ptr()) as *const u8), ((b"ipa_get_client_cb_type\0".as_ptr()) as *const u8), (520 as i32));
                        }
                    }
                }
            }
            client_cb = (((2 as i32)) as u32);
        }
    }
    return client_cb;
}

// source line 526
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_register_client_callback(mut client_cb: Option<unsafe extern "C" fn(bool) -> i32>, mut teth_port_state: Option<unsafe extern "C" fn() -> bool>, mut client_type: u32) {
    let mut client: u32 = 0 as u32;
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d entry\n\0".as_ptr()) as *const u8), ((b"ipa3_register_client_callback\0".as_ptr()) as *const u8), (532 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d entry\n\0".as_ptr()) as *const u8), ((b"ipa3_register_client_callback\0".as_ptr()) as *const u8), (532 as i32));
                }
            }
        }
    }
    client = ipa_get_client_cb_type(client_type);
    if ((client) == ((((2 as i32)) as u32))) {
        return;
    }
    if ((((match (client_cb) { Some(__f) => __f as usize, None => 0usize }) as u64)) == ((0 as u64))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d Bad Param\0".as_ptr()) as *const u8), ((b"ipa3_register_client_callback\0".as_ptr()) as *const u8), (539 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Bad Param\0".as_ptr()) as *const u8), ((b"ipa3_register_client_callback\0".as_ptr()) as *const u8), (539 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Bad Param\0".as_ptr()) as *const u8), ((b"ipa3_register_client_callback\0".as_ptr()) as *const u8), (539 as i32));
                    }
                }
            }
        }
        return;
    }
    if (!(((*((((&raw mut (*(ipa3_ctx)).client_lock_unlock)) as *mut Option<unsafe extern "C" fn(bool) -> i32>)).wrapping_offset((client) as isize))).is_some())) {
        (*((((&raw mut (*(ipa3_ctx)).client_lock_unlock)) as *mut Option<unsafe extern "C" fn(bool) -> i32>)).wrapping_offset((client) as isize)) = client_cb;
    }
    if (!(((*((((&raw mut (*(ipa3_ctx)).get_teth_port_state)) as *mut Option<unsafe extern "C" fn() -> bool>)).wrapping_offset((client) as isize))).is_some())) {
        (*((((&raw mut (*(ipa3_ctx)).get_teth_port_state)) as *mut Option<unsafe extern "C" fn() -> bool>)).wrapping_offset((client) as isize)) = teth_port_state;
    }
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa3_register_client_callback\0".as_ptr()) as *const u8), (547 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa3_register_client_callback\0".as_ptr()) as *const u8), (547 as i32));
                }
            }
        }
    }
}

// source line 551
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_deregister_client_callback(mut client_type: u32) {
    let mut client_cb: u32 = 0 as u32;
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d entry\n\0".as_ptr()) as *const u8), ((b"ipa3_deregister_client_callback\0".as_ptr()) as *const u8), (555 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d entry\n\0".as_ptr()) as *const u8), ((b"ipa3_deregister_client_callback\0".as_ptr()) as *const u8), (555 as i32));
                }
            }
        }
    }
    client_cb = ipa_get_client_cb_type(client_type);
    if ((client_cb) == ((((2 as i32)) as u32))) {
        return;
    }
    if ((((((match ((*((((&raw mut (*(ipa3_ctx)).client_lock_unlock)) as *mut Option<unsafe extern "C" fn(bool) -> i32>)).wrapping_offset((client_cb) as isize))) { Some(__f) => __f as usize, None => 0usize }) as u64)) == ((0 as u64)))) && (((((match ((*((((&raw mut (*(ipa3_ctx)).get_teth_port_state)) as *mut Option<unsafe extern "C" fn() -> bool>)).wrapping_offset((client_cb) as isize))) { Some(__f) => __f as usize, None => 0usize }) as u64)) == ((0 as u64))))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d client_lock_unlock is already NULL\0".as_ptr()) as *const u8), ((b"ipa3_deregister_client_callback\0".as_ptr()) as *const u8), (563 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d client_lock_unlock is already NULL\0".as_ptr()) as *const u8), ((b"ipa3_deregister_client_callback\0".as_ptr()) as *const u8), (563 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d client_lock_unlock is already NULL\0".as_ptr()) as *const u8), ((b"ipa3_deregister_client_callback\0".as_ptr()) as *const u8), (563 as i32));
                    }
                }
            }
        }
        return;
    }
    (*((((&raw mut (*(ipa3_ctx)).client_lock_unlock)) as *mut Option<unsafe extern "C" fn(bool) -> i32>)).wrapping_offset((client_cb) as isize)) = (Option::<unsafe extern "C" fn(bool) -> i32>::None);
    (*((((&raw mut (*(ipa3_ctx)).get_teth_port_state)) as *mut Option<unsafe extern "C" fn() -> bool>)).wrapping_offset((client_cb) as isize)) = (Option::<unsafe extern "C" fn() -> bool>::None);
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa3_deregister_client_callback\0".as_ptr()) as *const u8), (569 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa3_deregister_client_callback\0".as_ptr()) as *const u8), (569 as i32));
                }
            }
        }
    }
}

// source line 573
unsafe extern "C" fn client_lock_unlock_cb(mut client: u32, mut is_lock: bool) {
    let mut client_cb: u32 = 0 as u32;
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d entry\n\0".as_ptr()) as *const u8), ((b"client_lock_unlock_cb\0".as_ptr()) as *const u8), (577 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d entry\n\0".as_ptr()) as *const u8), ((b"client_lock_unlock_cb\0".as_ptr()) as *const u8), (577 as i32));
                }
            }
        }
    }
    client_cb = ipa_get_client_cb_type(client);
    if ((client_cb) == ((((2 as i32)) as u32))) {
        return;
    }
    if ((*((((&raw mut (*(ipa3_ctx)).client_lock_unlock)) as *mut Option<unsafe extern "C" fn(bool) -> i32>)).wrapping_offset((client_cb) as isize))).is_some() {
        (((*((((&raw mut (*(ipa3_ctx)).client_lock_unlock)) as *mut Option<unsafe extern "C" fn(bool) -> i32>)).wrapping_offset((client_cb) as isize))).unwrap_unchecked())(is_lock);
    }
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d exit\n\0".as_ptr()) as *const u8), ((b"client_lock_unlock_cb\0".as_ptr()) as *const u8), (586 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d exit\n\0".as_ptr()) as *const u8), ((b"client_lock_unlock_cb\0".as_ptr()) as *const u8), (586 as i32));
                }
            }
        }
    }
}

// source line 589
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_request_gsi_channel(mut params: *mut ipa_request_gsi_channel_params, mut out_params: *mut ipa_req_chan_out_params) -> i32 {
    let mut ipa_ep_idx: i32 = 0 as i32;
    let mut result: i32 = 0 as i32;
    let mut ep: *mut ipa3_ep_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_ep_context);
    let mut ep_status: ipahal_reg_ep_cfg_status = core::mem::zeroed::<ipahal_reg_ep_cfg_status>();
    let mut gsi_dev_hdl: u64 = 0 as u64;
    let mut gsi_res: u32 = 0 as u32;
    let mut gsi_ep_cfg_ptr: *const ipa_gsi_ep_config = (core::ptr::null_mut::<core::ffi::c_void>() as *const ipa_gsi_ep_config);
    let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut log_info__1: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut log_info__2: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut log_info__3: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut log_info__4: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    '__lbl_fail: {
        '__lbl_ipa_cfg_ep_fail: {
            '__lbl_write_evt_scratch_fail: {
                '__lbl_write_chan_scratch_fail: {
                    result = ((14 as i32)).wrapping_neg();
                    {
                        (0 as i32);
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d entry\n\0".as_ptr()) as *const u8), ((b"ipa3_request_gsi_channel\0".as_ptr()) as *const u8), (600 as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d entry\n\0".as_ptr()) as *const u8), ((b"ipa3_request_gsi_channel\0".as_ptr()) as *const u8), (600 as i32));
                                }
                            }
                        }
                    }
                    if ((((((params) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_request_gsi_channel_params)))) || (((out_params) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_req_chan_out_params)))))) || ((!(ipa3_is_legal_params(params))))) {
                        {
                            { {
}
_printk(((b"\x013ipa %s:%d bad parameters\n\0".as_ptr()) as *const u8), ((b"ipa3_request_gsi_channel\0".as_ptr()) as *const u8), (603 as i32)) };
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d bad parameters\n\0".as_ptr()) as *const u8), ((b"ipa3_request_gsi_channel\0".as_ptr()) as *const u8), (603 as i32));
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d bad parameters\n\0".as_ptr()) as *const u8), ((b"ipa3_request_gsi_channel\0".as_ptr()) as *const u8), (603 as i32));
                                    }
                                }
                            }
                        }
                        return ((22 as i32)).wrapping_neg();
                    }
                    ipa_ep_idx = ipa_get_ep_mapping((*(params)).client);
                    if ((ipa_ep_idx) == (((1 as i32)).wrapping_neg())) {
                        {
                            { {
}
_printk(((b"\x013ipa %s:%d fail to alloc EP.\n\0".as_ptr()) as *const u8), ((b"ipa3_request_gsi_channel\0".as_ptr()) as *const u8), (609 as i32)) };
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to alloc EP.\n\0".as_ptr()) as *const u8), ((b"ipa3_request_gsi_channel\0".as_ptr()) as *const u8), (609 as i32));
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to alloc EP.\n\0".as_ptr()) as *const u8), ((b"ipa3_request_gsi_channel\0".as_ptr()) as *const u8), (609 as i32));
                                    }
                                }
                            }
                        }
                        break '__lbl_fail;
                    }
                    ep = (((((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ipa_ep_idx) as isize))) as *mut ipa3_ep_context);
                    if ((*(ep)).valid) != 0 {
                        {
                            { {
}
_printk(((b"\x013ipa %s:%d EP already allocated.\n\0".as_ptr()) as *const u8), ((b"ipa3_request_gsi_channel\0".as_ptr()) as *const u8), (616 as i32)) };
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d EP already allocated.\n\0".as_ptr()) as *const u8), ((b"ipa3_request_gsi_channel\0".as_ptr()) as *const u8), (616 as i32));
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d EP already allocated.\n\0".as_ptr()) as *const u8), ((b"ipa3_request_gsi_channel\0".as_ptr()) as *const u8), (616 as i32));
                                    }
                                }
                            }
                        }
                        break '__lbl_fail;
                    }
                    memset((((((((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ipa_ep_idx) as isize))) as *mut ipa3_ep_context)) as *mut core::ffi::c_void), (0 as i32), (480u64));
                    {
                        (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *mut u8) });
                        (log_info).line = (621 as i32);
                        (log_info).r#type = (((1 as i32)) as u32);
                        (log_info).id_string = ((b"ipa3_request_gsi_channel\0".as_ptr()) as *const u8);
                        ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
                    }
                    (*(ep)).skip_ep_cfg = (*(params)).skip_ep_cfg;
                    (*(ep)).valid = (1 as i32);
                    (*(ep)).client = (*(params)).client;
                    (*(ep)).client_notify = (*(params)).notify;
                    (*(ep)).r#priv = (*(params)).r#priv;
                    (*(ep)).keep_ipa_awake = (*(params)).keep_ipa_awake;
                    if (!((((((*(ep)).client) < ((((134 as i32)) as u32)))) && ((((((*(ep)).client) & ((((1 as i32)) as u32)))) == ((0 as u32))))))) {
                        {
                            (0 as i32);
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Configuring QMB on USB CONS pipe\n\0".as_ptr()) as *const u8), ((b"ipa3_request_gsi_channel\0".as_ptr()) as *const u8), (633 as i32));
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Configuring QMB on USB CONS pipe\n\0".as_ptr()) as *const u8), ((b"ipa3_request_gsi_channel\0".as_ptr()) as *const u8), (633 as i32));
                                    }
                                }
                            }
                        }
                        if ((((((ipa_ep_idx) as u32)) >= ((*(ipa3_ctx)).ipa_num_pipes))) || (((((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ipa_ep_idx) as isize))).valid) == ((0 as i32))))) {
                            {
                                { {
}
_printk(((b"\x013ipa %s:%d bad parm.\n\0".as_ptr()) as *const u8), ((b"ipa3_request_gsi_channel\0".as_ptr()) as *const u8), (636 as i32)) };
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d bad parm.\n\0".as_ptr()) as *const u8), ((b"ipa3_request_gsi_channel\0".as_ptr()) as *const u8), (636 as i32));
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d bad parm.\n\0".as_ptr()) as *const u8), ((b"ipa3_request_gsi_channel\0".as_ptr()) as *const u8), (636 as i32));
                                        }
                                    }
                                }
                            }
                            {
                                (log_info__1).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *mut u8) });
                                (log_info__1).line = (637 as i32);
                                (log_info__1).r#type = (((1 as i32)) as u32);
                                (log_info__1).id_string = ((b"ipa3_request_gsi_channel\0".as_ptr()) as *const u8);
                                ipa3_dec_client_disable_clks((((&raw mut (log_info__1))) as *mut ipa_active_client_logging_info));
                            }
                            return ((22 as i32)).wrapping_neg();
                        }
                        result = ipa3_cfg_ep_cfg(((ipa_ep_idx) as u32), (((((&raw mut ((*(params)).ipa_ep_cfg).cfg)) as *mut ipa_ep_cfg_cfg)) as *const ipa_ep_cfg_cfg));
                        if (result) != 0 {
                            {
                                { {
}
_printk(((b"\x013ipa %s:%d fail to configure QMB.\n\0".as_ptr()) as *const u8), ((b"ipa3_request_gsi_channel\0".as_ptr()) as *const u8), (642 as i32)) };
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to configure QMB.\n\0".as_ptr()) as *const u8), ((b"ipa3_request_gsi_channel\0".as_ptr()) as *const u8), (642 as i32));
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to configure QMB.\n\0".as_ptr()) as *const u8), ((b"ipa3_request_gsi_channel\0".as_ptr()) as *const u8), (642 as i32));
                                        }
                                    }
                                }
                            }
                            {
                                (log_info__2).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *mut u8) });
                                (log_info__2).line = (643 as i32);
                                (log_info__2).r#type = (((1 as i32)) as u32);
                                (log_info__2).id_string = ((b"ipa3_request_gsi_channel\0".as_ptr()) as *const u8);
                                ipa3_dec_client_disable_clks((((&raw mut (log_info__2))) as *mut ipa_active_client_logging_info));
                            }
                            return result;
                        }
                    }
                    if (!((*(ep)).skip_ep_cfg)) {
                        if (ipa3_cfg_ep(((ipa_ep_idx) as u32), (((((&raw mut (*(params)).ipa_ep_cfg)) as *mut ipa_ep_cfg)) as *const ipa_ep_cfg))) != 0 {
                            {
                                { {
}
_printk(((b"\x013ipa %s:%d fail to configure EP.\n\0".as_ptr()) as *const u8), ((b"ipa3_request_gsi_channel\0".as_ptr()) as *const u8), (650 as i32)) };
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to configure EP.\n\0".as_ptr()) as *const u8), ((b"ipa3_request_gsi_channel\0".as_ptr()) as *const u8), (650 as i32));
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to configure EP.\n\0".as_ptr()) as *const u8), ((b"ipa3_request_gsi_channel\0".as_ptr()) as *const u8), (650 as i32));
                                        }
                                    }
                                }
                            }
                            break '__lbl_ipa_cfg_ep_fail;
                        }
                        memset((((((&raw mut (ep_status))) as *mut ipahal_reg_ep_cfg_status)) as *mut core::ffi::c_void), (0 as i32), (4u64));
                        if (ipa3_cfg_ep_status(((ipa_ep_idx) as u32), (((((&raw mut (ep_status))) as *mut ipahal_reg_ep_cfg_status)) as *const ipahal_reg_ep_cfg_status))) != 0 {
                            {
                                { {
}
_printk(((b"\x013ipa %s:%d fail to configure status of EP.\n\0".as_ptr()) as *const u8), ((b"ipa3_request_gsi_channel\0".as_ptr()) as *const u8), (656 as i32)) };
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to configure status of EP.\n\0".as_ptr()) as *const u8), ((b"ipa3_request_gsi_channel\0".as_ptr()) as *const u8), (656 as i32));
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to configure status of EP.\n\0".as_ptr()) as *const u8), ((b"ipa3_request_gsi_channel\0".as_ptr()) as *const u8), (656 as i32));
                                        }
                                    }
                                }
                            }
                            break '__lbl_ipa_cfg_ep_fail;
                        }
                        {
                            (0 as i32);
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ep configuration successful\n\0".as_ptr()) as *const u8), ((b"ipa3_request_gsi_channel\0".as_ptr()) as *const u8), (659 as i32));
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ep configuration successful\n\0".as_ptr()) as *const u8), ((b"ipa3_request_gsi_channel\0".as_ptr()) as *const u8), (659 as i32));
                                    }
                                }
                            }
                        }
                    } else {
                        {
                            (0 as i32);
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Skipping endpoint configuration.\n\0".as_ptr()) as *const u8), ((b"ipa3_request_gsi_channel\0".as_ptr()) as *const u8), (661 as i32));
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Skipping endpoint configuration.\n\0".as_ptr()) as *const u8), ((b"ipa3_request_gsi_channel\0".as_ptr()) as *const u8), (661 as i32));
                                    }
                                }
                            }
                        }
                        if ((((((((((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ipa_ep_idx) as isize))).client) < ((((134 as i32)) as u32)))) && (((((((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ipa_ep_idx) as isize))).client) & ((((1 as i32)) as u32)))) == ((0 as u32)))))) && (((((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ipa_ep_idx) as isize))).client) == ((((18 as i32)) as u32)))))) && ((!((ipa3_is_mhip_offload_enabled()) != 0)))) {
                            if (ipa3_cfg_ep_seq(((ipa_ep_idx) as u32), (((((&raw mut ((*(params)).ipa_ep_cfg).seq)) as *mut ipa_ep_cfg_seq)) as *const ipa_ep_cfg_seq))) != 0 {
                                {
                                    { {
}
_printk(((b"\x013ipa %s:%d fail to configure USB pipe seq\n\0".as_ptr()) as *const u8), ((b"ipa3_request_gsi_channel\0".as_ptr()) as *const u8), (667 as i32)) };
                                    if !(ipa3_ctx).is_null() {
                                        {
                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to configure USB pipe seq\n\0".as_ptr()) as *const u8), ((b"ipa3_request_gsi_channel\0".as_ptr()) as *const u8), (667 as i32));
                                            }
                                        }
                                        {
                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to configure USB pipe seq\n\0".as_ptr()) as *const u8), ((b"ipa3_request_gsi_channel\0".as_ptr()) as *const u8), (667 as i32));
                                            }
                                        }
                                    }
                                }
                                break '__lbl_ipa_cfg_ep_fail;
                            }
                        }
                    }
                    (*(out_params)).clnt_hdl = ((ipa_ep_idx) as u32);
                    result = ipa3_enable_data_path((*(out_params)).clnt_hdl);
                    if (result) != 0 {
                        {
                            { {
}
_printk(((b"\x013ipa %s:%d enable data path failed res=%d clnt=%d.\n\0".as_ptr()) as *const u8), ((b"ipa3_request_gsi_channel\0".as_ptr()) as *const u8), (678 as i32), result, (*(out_params)).clnt_hdl) };
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d enable data path failed res=%d clnt=%d.\n\0".as_ptr()) as *const u8), ((b"ipa3_request_gsi_channel\0".as_ptr()) as *const u8), (678 as i32), result, (*(out_params)).clnt_hdl);
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d enable data path failed res=%d clnt=%d.\n\0".as_ptr()) as *const u8), ((b"ipa3_request_gsi_channel\0".as_ptr()) as *const u8), (678 as i32), result, (*(out_params)).clnt_hdl);
                                    }
                                }
                            }
                        }
                        break '__lbl_ipa_cfg_ep_fail;
                    }
                    gsi_dev_hdl = (*(ipa3_ctx)).gsi_dev_hdl;
                    gsi_res = ((gsi_alloc_evt_ring((((&raw mut (*(params)).evt_ring_params)) as *mut gsi_evt_ring_props), gsi_dev_hdl, (((&raw mut (*(ep)).gsi_evt_ring_hdl)) as *mut u64))) as u32);
                    if ((gsi_res) != ((0 as u32))) {
                        {
                            { {
}
_printk(((b"\x013ipa %s:%d Error allocating event ring: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_request_gsi_channel\0".as_ptr()) as *const u8), (686 as i32), gsi_res) };
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Error allocating event ring: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_request_gsi_channel\0".as_ptr()) as *const u8), (686 as i32), gsi_res);
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Error allocating event ring: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_request_gsi_channel\0".as_ptr()) as *const u8), (686 as i32), gsi_res);
                                    }
                                }
                            }
                        }
                        result = ((14 as i32)).wrapping_neg();
                        break '__lbl_ipa_cfg_ep_fail;
                    }
                    gsi_res = ((gsi_write_evt_ring_scratch((*(ep)).gsi_evt_ring_hdl, (*(params)).evt_scratch)) as u32);
                    if ((gsi_res) != ((0 as u32))) {
                        {
                            { {
}
_printk(((b"\x013ipa %s:%d Error writing event ring scratch: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_request_gsi_channel\0".as_ptr()) as *const u8), (694 as i32), gsi_res) };
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Error writing event ring scratch: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_request_gsi_channel\0".as_ptr()) as *const u8), (694 as i32), gsi_res);
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Error writing event ring scratch: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_request_gsi_channel\0".as_ptr()) as *const u8), (694 as i32), gsi_res);
                                    }
                                }
                            }
                        }
                        result = ((14 as i32)).wrapping_neg();
                        break '__lbl_write_evt_scratch_fail;
                    }
                    gsi_ep_cfg_ptr = ipa_get_gsi_ep_info((*(ep)).client);
                    if ((gsi_ep_cfg_ptr) == ((core::ptr::null_mut::<core::ffi::c_void>() as *const ipa_gsi_ep_config))) {
                        {
                            { {
}
_printk(((b"\x013ipa %s:%d Error ipa_get_gsi_ep_info ret NULL\n\0".as_ptr()) as *const u8), ((b"ipa3_request_gsi_channel\0".as_ptr()) as *const u8), (701 as i32)) };
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Error ipa_get_gsi_ep_info ret NULL\n\0".as_ptr()) as *const u8), ((b"ipa3_request_gsi_channel\0".as_ptr()) as *const u8), (701 as i32));
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Error ipa_get_gsi_ep_info ret NULL\n\0".as_ptr()) as *const u8), ((b"ipa3_request_gsi_channel\0".as_ptr()) as *const u8), (701 as i32));
                                    }
                                }
                            }
                        }
                        result = ((14 as i32)).wrapping_neg();
                        break '__lbl_write_evt_scratch_fail;
                    }
                    ((*(params)).chan_params).evt_ring_hdl = (*(ep)).gsi_evt_ring_hdl;
                    ((*(params)).chan_params).ch_id = (((*(gsi_ep_cfg_ptr)).ipa_gsi_chan_num) as u8);
                    ((*(params)).chan_params).prefetch_mode = (*(gsi_ep_cfg_ptr)).prefetch_mode;
                    ((*(params)).chan_params).empty_lvl_threshold = (*(gsi_ep_cfg_ptr)).prefetch_threshold;
                    gsi_res = ((gsi_alloc_channel((((&raw mut (*(params)).chan_params)) as *mut gsi_chan_props), gsi_dev_hdl, (((&raw mut (*(ep)).gsi_chan_hdl)) as *mut u64))) as u32);
                    if ((gsi_res) != ((0 as u32))) {
                        {
                            { {
}
_printk(((b"\x013ipa %s:%d Error allocating channel: %d, chan_id: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_request_gsi_channel\0".as_ptr()) as *const u8), (715 as i32), gsi_res, ((((*(params)).chan_params).ch_id) as i32)) };
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Error allocating channel: %d, chan_id: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_request_gsi_channel\0".as_ptr()) as *const u8), (715 as i32), gsi_res, ((((*(params)).chan_params).ch_id) as i32));
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Error allocating channel: %d, chan_id: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_request_gsi_channel\0".as_ptr()) as *const u8), (715 as i32), gsi_res, ((((*(params)).chan_params).ch_id) as i32));
                                    }
                                }
                            }
                        }
                        result = ((14 as i32)).wrapping_neg();
                        break '__lbl_write_evt_scratch_fail;
                    }
                    memcpy((((((&raw mut (*(ep)).chan_scratch)) as *mut gsi_channel_scratch)) as *mut core::ffi::c_void), (((((&raw mut (*(params)).chan_scratch)) as *mut gsi_channel_scratch)) as *const core::ffi::c_void), (24u64));
                    if (((*(ipa3_ctx)).ipa_hw_type) < ((((14 as i32)) as u32))) {
                        gsi_xdci_channel_scratch::__bf_set_max_outstanding_tre((((&raw mut ((*(ep)).chan_scratch).xdci)) as *mut gsi_xdci_channel_scratch), ((((*(params)).chan_params).re_size).wrapping_mul((((*(gsi_ep_cfg_ptr)).ipa_if_tlv) as u32))));
                    }
                    gsi_res = ((gsi_write_channel_scratch((*(ep)).gsi_chan_hdl, (*(params)).chan_scratch)) as u32);
                    if ((gsi_res) != ((0 as u32))) {
                        {
                            { {
}
_printk(((b"\x013ipa %s:%d Error writing channel scratch: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_request_gsi_channel\0".as_ptr()) as *const u8), (737 as i32), gsi_res) };
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Error writing channel scratch: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_request_gsi_channel\0".as_ptr()) as *const u8), (737 as i32), gsi_res);
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Error writing channel scratch: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_request_gsi_channel\0".as_ptr()) as *const u8), (737 as i32), gsi_res);
                                    }
                                }
                            }
                        }
                        result = ((14 as i32)).wrapping_neg();
                        break '__lbl_write_chan_scratch_fail;
                    }
                    gsi_res = ((gsi_query_channel_db_addr((*(ep)).gsi_chan_hdl, (((&raw mut (*(out_params)).db_reg_phs_addr_lsb)) as *mut u32), (((&raw mut (*(out_params)).db_reg_phs_addr_msb)) as *mut u32))) as u32);
                    if ((gsi_res) != ((0 as u32))) {
                        {
                            { {
}
_printk(((b"\x013ipa %s:%d Error querying channel DB registers addresses: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_request_gsi_channel\0".as_ptr()) as *const u8), (747 as i32), gsi_res) };
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Error querying channel DB registers addresses: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_request_gsi_channel\0".as_ptr()) as *const u8), (747 as i32), gsi_res);
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Error querying channel DB registers addresses: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_request_gsi_channel\0".as_ptr()) as *const u8), (747 as i32), gsi_res);
                                    }
                                }
                            }
                        }
                        result = ((14 as i32)).wrapping_neg();
                        break '__lbl_write_chan_scratch_fail;
                    }
                    ((*(ep)).gsi_mem_info).evt_ring_len = ((*(params)).evt_ring_params).ring_len;
                    ((*(ep)).gsi_mem_info).evt_ring_base_addr = ((*(params)).evt_ring_params).ring_base_addr;
                    ((*(ep)).gsi_mem_info).evt_ring_base_vaddr = ((*(params)).evt_ring_params).ring_base_vaddr;
                    ((*(ep)).gsi_mem_info).chan_ring_len = ((*(params)).chan_params).ring_len;
                    ((*(ep)).gsi_mem_info).chan_ring_base_addr = ((*(params)).chan_params).ring_base_addr;
                    ((*(ep)).gsi_mem_info).chan_ring_base_vaddr = ((*(params)).chan_params).ring_base_vaddr;
                    (*((((&raw mut (*(ipa3_ctx)).skip_ep_cfg_shadow)) as *mut bool)).wrapping_offset((ipa_ep_idx) as isize)) = (*(ep)).skip_ep_cfg;
                    if (((!((*(ep)).skip_ep_cfg))) && ((((((*(params)).client) < ((((134 as i32)) as u32)))) && ((((((*(params)).client) & ((((1 as i32)) as u32)))) == ((0 as u32))))))) {
                        ipa3_install_dflt_flt_rules(((ipa_ep_idx) as u32));
                    }
                    {
                        (log_info__3).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *mut u8) });
                        (log_info__3).line = (767 as i32);
                        (log_info__3).r#type = (((1 as i32)) as u32);
                        (log_info__3).id_string = ((b"ipa3_request_gsi_channel\0".as_ptr()) as *const u8);
                        ipa3_dec_client_disable_clks((((&raw mut (log_info__3))) as *mut ipa_active_client_logging_info));
                    }
                    {
                        (0 as i32);
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d client %d (ep: %d) connected\n\0".as_ptr()) as *const u8), ((b"ipa3_request_gsi_channel\0".as_ptr()) as *const u8), (769 as i32), (*(params)).client, ipa_ep_idx);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d client %d (ep: %d) connected\n\0".as_ptr()) as *const u8), ((b"ipa3_request_gsi_channel\0".as_ptr()) as *const u8), (769 as i32), (*(params)).client, ipa_ep_idx);
                                }
                            }
                        }
                    }
                    {
                        (0 as i32);
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa3_request_gsi_channel\0".as_ptr()) as *const u8), (770 as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa3_request_gsi_channel\0".as_ptr()) as *const u8), (770 as i32));
                                }
                            }
                        }
                    }
                    return (0 as i32);
                } // label: write_chan_scratch_fail
                gsi_dealloc_channel((*(ep)).gsi_chan_hdl);
            } // label: write_evt_scratch_fail
            gsi_dealloc_evt_ring((*(ep)).gsi_evt_ring_hdl);
        } // label: ipa_cfg_ep_fail
        memset((((((((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ipa_ep_idx) as isize))) as *mut ipa3_ep_context)) as *mut core::ffi::c_void), (0 as i32), (480u64));
        {
            (log_info__4).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *mut u8) });
            (log_info__4).line = (780 as i32);
            (log_info__4).r#type = (((1 as i32)) as u32);
            (log_info__4).id_string = ((b"ipa3_request_gsi_channel\0".as_ptr()) as *const u8);
            ipa3_dec_client_disable_clks((((&raw mut (log_info__4))) as *mut ipa_active_client_logging_info));
        }
    } // label: fail
    return result;
    0 as i32
}

// source line 786
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_set_usb_max_packet_size(mut usb_max_packet_size: u32) -> i32 {
    let mut dev_scratch: gsi_device_scratch = core::mem::zeroed::<gsi_device_scratch>();
    let mut gsi_res: u32 = 0 as u32;
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d entry\n\0".as_ptr()) as *const u8), ((b"ipa3_set_usb_max_packet_size\0".as_ptr()) as *const u8), (792 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d entry\n\0".as_ptr()) as *const u8), ((b"ipa3_set_usb_max_packet_size\0".as_ptr()) as *const u8), (792 as i32));
                }
            }
        }
    }
    {
        let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
        (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *mut u8) });
        (log_info).line = (794 as i32);
        (log_info).r#type = (((1 as i32)) as u32);
        (log_info).id_string = ((b"ipa3_set_usb_max_packet_size\0".as_ptr()) as *const u8);
        ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
    }
    memset((((((&raw mut (dev_scratch))) as *mut gsi_device_scratch)) as *mut core::ffi::c_void), (0 as i32), (6u64));
    (dev_scratch).mhi_base_chan_idx_valid = ((0 as i32)) != 0;
    (dev_scratch).max_usb_pkt_size_valid = ((1 as i32)) != 0;
    (dev_scratch).max_usb_pkt_size = ((usb_max_packet_size) as u16);
    gsi_res = ((gsi_write_device_scratch((*(ipa3_ctx)).gsi_dev_hdl, (((&raw mut (dev_scratch))) as *mut gsi_device_scratch))) as u32);
    if ((gsi_res) != ((0 as u32))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d Error writing device scratch: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_set_usb_max_packet_size\0".as_ptr()) as *const u8), (804 as i32), gsi_res) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Error writing device scratch: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_set_usb_max_packet_size\0".as_ptr()) as *const u8), (804 as i32), gsi_res);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Error writing device scratch: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_set_usb_max_packet_size\0".as_ptr()) as *const u8), (804 as i32), gsi_res);
                    }
                }
            }
        }
        {
            let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
            (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *mut u8) });
            (log_info).line = (805 as i32);
            (log_info).r#type = (((1 as i32)) as u32);
            (log_info).id_string = ((b"ipa3_set_usb_max_packet_size\0".as_ptr()) as *const u8);
            ipa3_dec_client_disable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
        }
        return ((14 as i32)).wrapping_neg();
    }
    {
        let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
        (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *mut u8) });
        (log_info).line = (808 as i32);
        (log_info).r#type = (((1 as i32)) as u32);
        (log_info).id_string = ((b"ipa3_set_usb_max_packet_size\0".as_ptr()) as *const u8);
        ipa3_dec_client_disable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
    }
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa3_set_usb_max_packet_size\0".as_ptr()) as *const u8), (810 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa3_set_usb_max_packet_size\0".as_ptr()) as *const u8), (810 as i32));
                }
            }
        }
    }
    return (0 as i32);
}

// source line 824
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_get_usb_gsi_stats(mut stats: *mut ipa_uc_dbg_ring_stats) -> i32 {
    let mut i: i32 = 0 as i32;
    if (!(!((((*(ipa3_ctx)).usb_ctx).dbg_stats).uc_dbg_stats_mmio).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    {
        let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
        (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *mut u8) });
        (log_info).line = (831 as i32);
        (log_info).r#type = (((1 as i32)) as u32);
        (log_info).id_string = ((b"ipa3_get_usb_gsi_stats\0".as_ptr()) as *const u8);
        ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut ((*(stats)).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset((i) as isize))).ringFull)) as *mut u32, ioread32((((((((((((*(ipa3_ctx)).usb_ctx).dbg_stats).uc_dbg_stats_mmio) as *mut u8).wrapping_offset((((i).wrapping_mul((20 as i32)))) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((0 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void)));
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut ((*(stats)).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset((i) as isize))).ringEmpty)) as *mut u32, ioread32((((((((((((*(ipa3_ctx)).usb_ctx).dbg_stats).uc_dbg_stats_mmio) as *mut u8).wrapping_offset((((i).wrapping_mul((20 as i32)))) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((4 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void)));
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut ((*(stats)).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset((i) as isize))).ringUsageHigh)) as *mut u32, ioread32((((((((((((*(ipa3_ctx)).usb_ctx).dbg_stats).uc_dbg_stats_mmio) as *mut u8).wrapping_offset((((i).wrapping_mul((20 as i32)))) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((8 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void)));
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut ((*(stats)).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset((i) as isize))).ringUsageLow)) as *mut u32, ioread32((((((((((((*(ipa3_ctx)).usb_ctx).dbg_stats).uc_dbg_stats_mmio) as *mut u8).wrapping_offset((((i).wrapping_mul((20 as i32)))) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((12 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void)));
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut ((*(stats)).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset((i) as isize))).RingUtilCount)) as *mut u32, ioread32((((((((((((*(ipa3_ctx)).usb_ctx).dbg_stats).uc_dbg_stats_mmio) as *mut u8).wrapping_offset((((i).wrapping_mul((20 as i32)))) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((16 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void)));
        }
    }
    {
        let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
        (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *mut u8) });
        (log_info).line = (854 as i32);
        (log_info).r#type = (((1 as i32)) as u32);
        (log_info).id_string = ((b"ipa3_get_usb_gsi_stats\0".as_ptr()) as *const u8);
        ipa3_dec_client_disable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
    }
    return (0 as i32);
}

// source line 861
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_xdci_connect(mut clnt_hdl: u32) -> i32 {
    let mut result: i32 = 0 as i32;
    let mut ep: *mut ipa3_ep_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_ep_context);
    let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut log_info__1: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    '__lbl_exit: {
        '__lbl_stop_ch: {
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d entry\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_connect\0".as_ptr()) as *const u8), (866 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d entry\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_connect\0".as_ptr()) as *const u8), (866 as i32));
                        }
                    }
                }
            }
            if ((((clnt_hdl) >= ((*(ipa3_ctx)).ipa_num_pipes))) || (((((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((clnt_hdl) as isize))).valid) == ((0 as i32))))) {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d Bad parameter.\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_connect\0".as_ptr()) as *const u8), (870 as i32)) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Bad parameter.\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_connect\0".as_ptr()) as *const u8), (870 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Bad parameter.\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_connect\0".as_ptr()) as *const u8), (870 as i32));
                            }
                        }
                    }
                }
                return ((22 as i32)).wrapping_neg();
            }
            ep = (((((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((clnt_hdl) as isize))) as *mut ipa3_ep_context);
            {
                (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *mut u8) });
                (log_info).line = (875 as i32);
                (log_info).r#type = (0 as u32);
                (log_info).id_string = (if ((((ipa3_get_client_mapping(((clnt_hdl) as i32))) < ((0 as u32)))) || (((ipa3_get_client_mapping(((clnt_hdl) as i32))) >= ((((134 as i32)) as u32))))) { ((b"Invalid Client\0".as_ptr()) as *const u8) } else { (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((ipa3_get_client_mapping(((clnt_hdl) as i32))) as isize)) });
                ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
            }
            result = ipa3_start_gsi_channel(clnt_hdl);
            if (result) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d failed to start gsi channel clnt_hdl=%u\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_connect\0".as_ptr()) as *const u8), (879 as i32), clnt_hdl) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to start gsi channel clnt_hdl=%u\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_connect\0".as_ptr()) as *const u8), (879 as i32), clnt_hdl);
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to start gsi channel clnt_hdl=%u\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_connect\0".as_ptr()) as *const u8), (879 as i32), clnt_hdl);
                            }
                        }
                    }
                }
                break '__lbl_exit;
            }
            result = ipa3_enable_data_path(clnt_hdl);
            if (result) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d enable data path failed res=%d clnt_hdl=%d.\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_connect\0".as_ptr()) as *const u8), (886 as i32), result, clnt_hdl) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d enable data path failed res=%d clnt_hdl=%d.\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_connect\0".as_ptr()) as *const u8), (886 as i32), result, clnt_hdl);
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d enable data path failed res=%d clnt_hdl=%d.\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_connect\0".as_ptr()) as *const u8), (886 as i32), result, clnt_hdl);
                            }
                        }
                    }
                }
                break '__lbl_stop_ch;
            }
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_connect\0".as_ptr()) as *const u8), (890 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_connect\0".as_ptr()) as *const u8), (890 as i32));
                        }
                    }
                }
            }
            break '__lbl_exit;
        } // label: stop_ch
        ipa_stop_gsi_channel(clnt_hdl);
    } // label: exit
    {
        (log_info__1).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *mut u8) });
        (log_info__1).line = (896 as i32);
        (log_info__1).r#type = (0 as u32);
        (log_info__1).id_string = (if ((((ipa3_get_client_mapping(((clnt_hdl) as i32))) < ((0 as u32)))) || (((ipa3_get_client_mapping(((clnt_hdl) as i32))) >= ((((134 as i32)) as u32))))) { ((b"Invalid Client\0".as_ptr()) as *const u8) } else { (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((ipa3_get_client_mapping(((clnt_hdl) as i32))) as isize)) });
        ipa3_dec_client_disable_clks((((&raw mut (log_info__1))) as *mut ipa_active_client_logging_info));
    }
    return result;
    0 as i32
}

// source line 902
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_xdci_start(mut clnt_hdl: u32, mut xferrscidx: u8, mut xferrscidx_valid: bool) -> i32 {
    let mut ep: *mut ipa3_ep_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_ep_context);
    let mut result: i32 = 0 as i32;
    let mut gsi_res: u32 = 0 as u32;
    let mut ep_cfg_ctrl: ipa_ep_cfg_ctrl = core::mem::zeroed::<ipa_ep_cfg_ctrl>();
    let mut holb_max_cnt: u32 = 0 as u32;
    let mut code: i32 = 0 as i32;
    let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut log_info__1: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut log_info__2: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    '__lbl_write_chan_scratch_fail: {
        result = ((14 as i32)).wrapping_neg();
        holb_max_cnt = (((*(ipa3_ctx)).uc_ctx).holb_monitor).max_cnt_usb;
        code = (0 as i32);
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d entry\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_start\0".as_ptr()) as *const u8), (911 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d entry\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_start\0".as_ptr()) as *const u8), (911 as i32));
                    }
                }
            }
        }
        if ((((((clnt_hdl) >= ((*(ipa3_ctx)).ipa_num_pipes))) || (((((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((clnt_hdl) as isize))).valid) == ((0 as i32)))))) || (((((xferrscidx) as i32)) > ((127 as i32))))) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d Bad parameters.\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_start\0".as_ptr()) as *const u8), (915 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Bad parameters.\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_start\0".as_ptr()) as *const u8), (915 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Bad parameters.\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_start\0".as_ptr()) as *const u8), (915 as i32));
                        }
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        ep = (((((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((clnt_hdl) as isize))) as *mut ipa3_ep_context);
        {
            (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *mut u8) });
            (log_info).line = (920 as i32);
            (log_info).r#type = (0 as u32);
            (log_info).id_string = (if ((((ipa3_get_client_mapping(((clnt_hdl) as i32))) < ((0 as u32)))) || (((ipa3_get_client_mapping(((clnt_hdl) as i32))) >= ((((134 as i32)) as u32))))) { ((b"Invalid Client\0".as_ptr()) as *const u8) } else { (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((ipa3_get_client_mapping(((clnt_hdl) as i32))) as isize)) });
            ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
        }
        if xferrscidx_valid {
            gsi_xdci_channel_scratch::__bf_set_xferrscidx((((&raw mut ((*(ep)).chan_scratch).xdci)) as *mut gsi_xdci_channel_scratch), ((xferrscidx) as u32));
            gsi_res = ((gsi_write_channel_scratch((*(ep)).gsi_chan_hdl, (*(ep)).chan_scratch)) as u32);
            if ((gsi_res) != ((0 as u32))) {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d Error writing channel scratch: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_start\0".as_ptr()) as *const u8), (927 as i32), gsi_res) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Error writing channel scratch: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_start\0".as_ptr()) as *const u8), (927 as i32), gsi_res);
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Error writing channel scratch: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_start\0".as_ptr()) as *const u8), (927 as i32), gsi_res);
                            }
                        }
                    }
                }
                break '__lbl_write_chan_scratch_fail;
            }
        }
        if (((((((*(ep)).client) < ((((134 as i32)) as u32)))) && ((((((*(ep)).client) & ((((1 as i32)) as u32)))) == ((0 as u32)))))) && (((((*(ep)).skip_ep_cfg) as i32)) != 0)) {
            memset((((((&raw mut (ep_cfg_ctrl))) as *mut ipa_ep_cfg_ctrl)) as *mut core::ffi::c_void), (0 as i32), (2u64));
            (ep_cfg_ctrl).ipa_ep_delay = ((1 as i32)) != 0;
            (*(ep)).ep_delay_set = ((1 as i32)) != 0;
            result = ipa_cfg_ep_ctrl(clnt_hdl, (((((&raw mut (ep_cfg_ctrl))) as *mut ipa_ep_cfg_ctrl)) as *const ipa_ep_cfg_ctrl));
            if (result) != 0 {
                { {
}
_printk(((b"\x013ipa %s:%d client (ep: %d) failed result=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_start\0".as_ptr()) as *const u8), (940 as i32), clnt_hdl, result) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d client (ep: %d) failed result=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_start\0".as_ptr()) as *const u8), (940 as i32), clnt_hdl, result);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d client (ep: %d) failed result=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_start\0".as_ptr()) as *const u8), (940 as i32), clnt_hdl, result);
                        }
                    }
                }
            } else {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d client (ep: %d) success\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_start\0".as_ptr()) as *const u8), (942 as i32), clnt_hdl);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d client (ep: %d) success\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_start\0".as_ptr()) as *const u8), (942 as i32), clnt_hdl);
                        }
                    }
                }
            }
        } else {
            (*(ep)).ep_delay_set = ((0 as i32)) != 0;
        }
        gsi_res = ((gsi_start_channel((*(ep)).gsi_chan_hdl)) as u32);
        if ((gsi_res) != ((0 as u32))) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d Error starting channel: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_start\0".as_ptr()) as *const u8), (949 as i32), gsi_res) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Error starting channel: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_start\0".as_ptr()) as *const u8), (949 as i32), gsi_res);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Error starting channel: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_start\0".as_ptr()) as *const u8), (949 as i32), gsi_res);
                        }
                    }
                }
            }
            break '__lbl_write_chan_scratch_fail;
        }
        if (((((((((((((((*(ep)).client) == ((((19 as i32)) as u32)))) || ((((*(ep)).client) == ((((13 as i32)) as u32)))))) || ((((*(ep)).client) == ((((11 as i32)) as u32)))))) || ((((*(ep)).client) == ((((87 as i32)) as u32)))))) || ((((*(ep)).client) == ((((89 as i32)) as u32)))))) || ((((*(ep)).client) == ((((91 as i32)) as u32)))))) || ((((*(ep)).client) == ((((93 as i32)) as u32))))) {
            result = ipa3_uc_client_add_holb_monitor((((*(ep)).gsi_chan_hdl) as u16), (((3 as i32)) as u32), holb_max_cnt, (0 as u8));
            if (result) != 0 {
                { {
}
_printk(((b"\x013ipa %s:%d Add HOLB monitor failed for gsi ch %lu\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_start\0".as_ptr()) as *const u8), (959 as i32), (*(ep)).gsi_chan_hdl) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Add HOLB monitor failed for gsi ch %lu\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_start\0".as_ptr()) as *const u8), (959 as i32), (*(ep)).gsi_chan_hdl);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Add HOLB monitor failed for gsi ch %lu\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_start\0".as_ptr()) as *const u8), (959 as i32), (*(ep)).gsi_chan_hdl);
                        }
                    }
                }
            }
        }
        if (((((((((((*(ep)).client) < ((((134 as i32)) as u32)))) && ((((((*(ep)).client) & ((((1 as i32)) as u32)))) == ((0 as u32)))))) && (((((*(ep)).skip_ep_cfg) as i32)) != 0))) && (((((*(ipa3_ctx)).ipa_endp_delay_wa) as i32)) != 0))) && ((!((ipa3_is_mhip_offload_enabled()) != 0)))) {
            gsi_res = ((gsi_enable_flow_control_ee((((*(ep)).gsi_chan_hdl) as u32), (0 as u32), (((&raw mut (code))) as *mut i32))) as u32);
            if ((gsi_res) == ((0 as u32))) {
                {
                    (0 as i32);
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d flow control success gsi ch %lu with code %d\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_start\0".as_ptr()) as *const u8), (969 as i32), (*(ep)).gsi_chan_hdl, code);
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d flow control success gsi ch %lu with code %d\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_start\0".as_ptr()) as *const u8), (969 as i32), (*(ep)).gsi_chan_hdl, code);
                            }
                        }
                    }
                }
            } else {
                {
                    (0 as i32);
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to flow control gsi ch %lu code %d\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_start\0".as_ptr()) as *const u8), (972 as i32), (*(ep)).gsi_chan_hdl, code);
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to flow control gsi ch %lu code %d\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_start\0".as_ptr()) as *const u8), (972 as i32), (*(ep)).gsi_chan_hdl, code);
                            }
                        }
                    }
                }
            }
        }
        ipa3_start_gsi_debug_monitor(clnt_hdl);
        if (!((*(ep)).keep_ipa_awake)) {
            (log_info__1).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *mut u8) });
            (log_info__1).line = (977 as i32);
            (log_info__1).r#type = (0 as u32);
            (log_info__1).id_string = (if ((((ipa3_get_client_mapping(((clnt_hdl) as i32))) < ((0 as u32)))) || (((ipa3_get_client_mapping(((clnt_hdl) as i32))) >= ((((134 as i32)) as u32))))) { ((b"Invalid Client\0".as_ptr()) as *const u8) } else { (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((ipa3_get_client_mapping(((clnt_hdl) as i32))) as isize)) });
            ipa3_dec_client_disable_clks((((&raw mut (log_info__1))) as *mut ipa_active_client_logging_info));
        }
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_start\0".as_ptr()) as *const u8), (979 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_start\0".as_ptr()) as *const u8), (979 as i32));
                    }
                }
            }
        }
        return (0 as i32);
    } // label: write_chan_scratch_fail
    {
        (log_info__2).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *mut u8) });
        (log_info__2).line = (983 as i32);
        (log_info__2).r#type = (0 as u32);
        (log_info__2).id_string = (if ((((ipa3_get_client_mapping(((clnt_hdl) as i32))) < ((0 as u32)))) || (((ipa3_get_client_mapping(((clnt_hdl) as i32))) >= ((((134 as i32)) as u32))))) { ((b"Invalid Client\0".as_ptr()) as *const u8) } else { (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((ipa3_get_client_mapping(((clnt_hdl) as i32))) as isize)) });
        ipa3_dec_client_disable_clks((((&raw mut (log_info__2))) as *mut ipa_active_client_logging_info));
    }
    return result;
    0 as i32
}

// source line 988
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_get_gsi_chan_info(mut gsi_chan_info: *mut gsi_chan_info, mut chan_hdl: u64) -> i32 {
    let mut gsi_res: u32 = 0 as u32;
    memset(((gsi_chan_info) as *mut core::ffi::c_void), (0 as i32), (40u64));
    gsi_res = ((gsi_query_channel_info(chan_hdl, gsi_chan_info)) as u32);
    if ((gsi_res) != ((0 as u32))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d Error querying channel info: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_get_gsi_chan_info\0".as_ptr()) as *const u8), (996 as i32), gsi_res) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Error querying channel info: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_get_gsi_chan_info\0".as_ptr()) as *const u8), (996 as i32), gsi_res);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Error querying channel info: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_get_gsi_chan_info\0".as_ptr()) as *const u8), (996 as i32), gsi_res);
                    }
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    if (!((*(gsi_chan_info)).evt_valid)) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d Event info invalid\n\0".as_ptr()) as *const u8), ((b"ipa3_get_gsi_chan_info\0".as_ptr()) as *const u8), (1000 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Event info invalid\n\0".as_ptr()) as *const u8), ((b"ipa3_get_gsi_chan_info\0".as_ptr()) as *const u8), (1000 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Event info invalid\n\0".as_ptr()) as *const u8), ((b"ipa3_get_gsi_chan_info\0".as_ptr()) as *const u8), (1000 as i32));
                    }
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 1007
unsafe extern "C" fn ipa3_is_xdci_channel_with_given_info_empty(mut ep: *mut ipa3_ep_context, mut chan_info: *mut gsi_chan_info) -> bool {
    let mut is_empty: bool = ((0 as i32)) != 0;
    if (!((((((*(ep)).client) < ((((134 as i32)) as u32)))) && ((((((*(ep)).client) & ((((1 as i32)) as u32)))) == ((((1 as i32)) as u32))))))) {
        is_empty = (((*(chan_info)).rp) == ((*(chan_info)).wp));
    } else {
        if (((*(chan_info)).wp) != (((((((*(ep)).gsi_mem_info).chan_ring_base_addr).wrapping_add(((((*(ep)).gsi_mem_info).chan_ring_len) as u64)))).wrapping_sub((((16 as i32)) as u64))))) {
            is_empty = (((*(chan_info)).wp) == ((*(chan_info)).evt_rp));
        } else {
            is_empty = ((((*(ep)).gsi_mem_info).chan_ring_base_addr) == ((*(chan_info)).evt_rp));
        }
    }
    return is_empty;
}

// source line 1036
unsafe extern "C" fn ipa3_is_xdci_channel_empty(mut ep: *mut ipa3_ep_context, mut is_empty: *mut bool) -> i32 {
    let mut chan_info: gsi_chan_info = core::mem::zeroed::<gsi_chan_info>();
    let mut res: i32 = 0 as i32;
    if (((((!(!(ep).is_null()))) || ((!(!(is_empty).is_null()))))) || ((!(((*(ep)).valid) != 0)))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d Input Error\n\0".as_ptr()) as *const u8), ((b"ipa3_is_xdci_channel_empty\0".as_ptr()) as *const u8), (1043 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Input Error\n\0".as_ptr()) as *const u8), ((b"ipa3_is_xdci_channel_empty\0".as_ptr()) as *const u8), (1043 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Input Error\n\0".as_ptr()) as *const u8), ((b"ipa3_is_xdci_channel_empty\0".as_ptr()) as *const u8), (1043 as i32));
                    }
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    res = ipa3_get_gsi_chan_info((((&raw mut (chan_info))) as *mut gsi_chan_info), (*(ep)).gsi_chan_hdl);
    if (res) != 0 {
        {
            { {
}
_printk(((b"\x013ipa %s:%d Failed to get GSI channel info\n\0".as_ptr()) as *const u8), ((b"ipa3_is_xdci_channel_empty\0".as_ptr()) as *const u8), (1049 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Failed to get GSI channel info\n\0".as_ptr()) as *const u8), ((b"ipa3_is_xdci_channel_empty\0".as_ptr()) as *const u8), (1049 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Failed to get GSI channel info\n\0".as_ptr()) as *const u8), ((b"ipa3_is_xdci_channel_empty\0".as_ptr()) as *const u8), (1049 as i32));
                    }
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    (*(is_empty)) = ipa3_is_xdci_channel_with_given_info_empty(ep, (((&raw mut (chan_info))) as *mut gsi_chan_info));
    return (0 as i32);
}

// source line 1058
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_enable_force_clear(mut request_id: u32, mut throttle_source: bool, mut source_pipe_bitmask: u32, mut source_pipe_reg_idx: u32) -> i32 {
    let mut req: ipa_enable_force_clear_datapath_req_msg_v01 = core::mem::zeroed::<ipa_enable_force_clear_datapath_req_msg_v01>();
    let mut result: i32 = 0 as i32;
    if (((*(ipa3_ctx)).platform_type) == ((((2 as i32)) as u32))) {
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d APQ platform - ignore force clear\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_force_clear\0".as_ptr()) as *const u8), (1065 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d APQ platform - ignore force clear\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_force_clear\0".as_ptr()) as *const u8), (1065 as i32));
                    }
                }
            }
        }
        return (0 as i32);
    }
    memset((((((&raw mut (req))) as *mut ipa_enable_force_clear_datapath_req_msg_v01)) as *mut core::ffi::c_void), (0 as i32), (28u64));
    (req).request_id = request_id;
    if (((*(ipa3_ctx)).ipa_hw_type) < ((((21 as i32)) as u32))) {
        { let mut __ret_warn_on: i32 = (((!((!((source_pipe_reg_idx) != 0))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipa_client_58();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
        (req).source_pipe_bitmask = source_pipe_bitmask;
    } else {
        (req).source_pipe_bitmask_ext_valid = (((1 as i32)) as u8);
        (*((((&raw mut (req).source_pipe_bitmask_ext)) as *mut u32)).wrapping_offset((source_pipe_reg_idx) as isize)) = source_pipe_bitmask;
    }
    if throttle_source {
        (req).throttle_source_valid = (((1 as i32)) as u8);
        (req).throttle_source = (((1 as i32)) as u8);
    }
    result = ipa3_qmi_enable_force_clear_datapath_send((((&raw mut (req))) as *mut ipa_enable_force_clear_datapath_req_msg_v01));
    if (result) != 0 {
        {
            { {
}
_printk(((b"\x013ipa %s:%d ipa3_qmi_enable_force_clear_datapath_send failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_force_clear\0".as_ptr()) as *const u8), (1086 as i32), result) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ipa3_qmi_enable_force_clear_datapath_send failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_force_clear\0".as_ptr()) as *const u8), (1086 as i32), result);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ipa3_qmi_enable_force_clear_datapath_send failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_enable_force_clear\0".as_ptr()) as *const u8), (1086 as i32), result);
                    }
                }
            }
        }
        return result;
    }
    return (0 as i32);
}

// source line 1093
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_disable_force_clear(mut request_id: u32) -> i32 {
    let mut req: ipa_disable_force_clear_datapath_req_msg_v01 = core::mem::zeroed::<ipa_disable_force_clear_datapath_req_msg_v01>();
    let mut result: i32 = 0 as i32;
    if (((*(ipa3_ctx)).platform_type) == ((((2 as i32)) as u32))) {
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d APQ platform - ignore force clear\n\0".as_ptr()) as *const u8), ((b"ipa3_disable_force_clear\0".as_ptr()) as *const u8), (1099 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d APQ platform - ignore force clear\n\0".as_ptr()) as *const u8), ((b"ipa3_disable_force_clear\0".as_ptr()) as *const u8), (1099 as i32));
                    }
                }
            }
        }
        return (0 as i32);
    }
    memset((((((&raw mut (req))) as *mut ipa_disable_force_clear_datapath_req_msg_v01)) as *mut core::ffi::c_void), (0 as i32), (4u64));
    (req).request_id = request_id;
    result = ipa3_qmi_disable_force_clear_datapath_send((((&raw mut (req))) as *mut ipa_disable_force_clear_datapath_req_msg_v01));
    if (result) != 0 {
        {
            { {
}
_printk(((b"\x013ipa %s:%d ipa3_qmi_disable_force_clear_datapath_send failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_disable_force_clear\0".as_ptr()) as *const u8), (1108 as i32), result) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ipa3_qmi_disable_force_clear_datapath_send failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_disable_force_clear\0".as_ptr()) as *const u8), (1108 as i32), result);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ipa3_qmi_disable_force_clear_datapath_send failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_disable_force_clear\0".as_ptr()) as *const u8), (1108 as i32), result);
                    }
                }
            }
        }
        return result;
    }
    return (0 as i32);
}

// source line 1116
unsafe extern "C" fn ipa3_xdci_stop_gsi_channel(mut clnt_hdl: u32, mut stop_in_proc: *mut bool) -> i32 {
    let mut res: i32 = 0 as i32;
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d entry\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_stop_gsi_channel\0".as_ptr()) as *const u8), (1120 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d entry\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_stop_gsi_channel\0".as_ptr()) as *const u8), (1120 as i32));
                }
            }
        }
    }
    if ((((((clnt_hdl) >= ((*(ipa3_ctx)).ipa_num_pipes))) || (((((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((clnt_hdl) as isize))).valid) == ((0 as i32)))))) || ((!(!(stop_in_proc).is_null())))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d Bad parameter.\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_stop_gsi_channel\0".as_ptr()) as *const u8), (1124 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Bad parameter.\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_stop_gsi_channel\0".as_ptr()) as *const u8), (1124 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Bad parameter.\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_stop_gsi_channel\0".as_ptr()) as *const u8), (1124 as i32));
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    res = ipa_stop_gsi_channel(clnt_hdl);
    if ((((((res) != ((0 as i32)))) && (((res) != (((12 as i32)).wrapping_neg()))))) && (((res) != (((11 as i32)).wrapping_neg())))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d xDCI stop channel failed res=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_stop_gsi_channel\0".as_ptr()) as *const u8), (1131 as i32), res) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d xDCI stop channel failed res=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_stop_gsi_channel\0".as_ptr()) as *const u8), (1131 as i32), res);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d xDCI stop channel failed res=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_stop_gsi_channel\0".as_ptr()) as *const u8), (1131 as i32), res);
                    }
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    if (res) != 0 {
        (*(stop_in_proc)) = ((1 as i32)) != 0;
    } else {
        (*(stop_in_proc)) = ((0 as i32)) != 0;
    }
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d xDCI channel is %s (result=%d)\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_stop_gsi_channel\0".as_ptr()) as *const u8), (1141 as i32), (if (res) != 0 { ((b"STOP_IN_PROC/TimeOut\0".as_ptr()) as *mut u8) } else { ((b"STOP\0".as_ptr()) as *mut u8) }), res);
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d xDCI channel is %s (result=%d)\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_stop_gsi_channel\0".as_ptr()) as *const u8), (1141 as i32), (if (res) != 0 { ((b"STOP_IN_PROC/TimeOut\0".as_ptr()) as *mut u8) } else { ((b"STOP\0".as_ptr()) as *mut u8) }), res);
                }
            }
        }
    }
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_stop_gsi_channel\0".as_ptr()) as *const u8), (1143 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_stop_gsi_channel\0".as_ptr()) as *const u8), (1143 as i32));
                }
            }
        }
    }
    return (0 as i32);
}

// source line 1148
unsafe extern "C" fn ipa3_xdci_stop_gsi_ch_brute_force(mut clnt_hdl: u32, mut stop_in_proc: *mut bool) -> i32 {
    let mut jiffies_start: u64 = 0 as u64;
    let mut jiffies_timeout: u64 = msecs_to_jiffies((((5 as i32)) as u32));
    let mut res: i32 = 0 as i32;
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d entry\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_stop_gsi_ch_brute_force\0".as_ptr()) as *const u8), (1156 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d entry\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_stop_gsi_ch_brute_force\0".as_ptr()) as *const u8), (1156 as i32));
                }
            }
        }
    }
    if ((((((clnt_hdl) >= ((*(ipa3_ctx)).ipa_num_pipes))) || (((((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((clnt_hdl) as isize))).valid) == ((0 as i32)))))) || ((!(!(stop_in_proc).is_null())))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d Bad parameter.\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_stop_gsi_ch_brute_force\0".as_ptr()) as *const u8), (1160 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Bad parameter.\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_stop_gsi_ch_brute_force\0".as_ptr()) as *const u8), (1160 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Bad parameter.\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_stop_gsi_ch_brute_force\0".as_ptr()) as *const u8), (1160 as i32));
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    jiffies_start = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
    '__kf_loop_1: while ((1 as i32)) != 0 {
        res = ipa3_xdci_stop_gsi_channel(clnt_hdl, stop_in_proc);
        if (res) != 0 {
            {
                { {
}
_printk(((b"\x013ipa %s:%d failed to stop xDCI channel hdl=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_stop_gsi_ch_brute_force\0".as_ptr()) as *const u8), (1170 as i32), clnt_hdl) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to stop xDCI channel hdl=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_stop_gsi_ch_brute_force\0".as_ptr()) as *const u8), (1170 as i32), clnt_hdl);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to stop xDCI channel hdl=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_stop_gsi_ch_brute_force\0".as_ptr()) as *const u8), (1170 as i32), clnt_hdl);
                        }
                    }
                }
            }
            return res;
        }
        if (!((*(stop_in_proc)))) {
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d xDCI channel STOP hdl=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_stop_gsi_ch_brute_force\0".as_ptr()) as *const u8), (1175 as i32), clnt_hdl);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d xDCI channel STOP hdl=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_stop_gsi_ch_brute_force\0".as_ptr()) as *const u8), (1175 as i32), clnt_hdl);
                        }
                    }
                }
            }
            return res;
        }
        udelay((((200 as i32)) as u64));
        if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((jiffies_start).wrapping_add(jiffies_timeout))).wrapping_sub(core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64)))) as i64)) < ((0 as i64))))) {
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d timeout waiting for xDCI channel emptiness\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_stop_gsi_ch_brute_force\0".as_ptr()) as *const u8), (1186 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d timeout waiting for xDCI channel emptiness\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_stop_gsi_ch_brute_force\0".as_ptr()) as *const u8), (1186 as i32));
                        }
                    }
                }
            }
            return res;
        }
    }
    0 as i32
}

// source line 1192
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_remove_secondary_flow_ctrl(mut gsi_chan_hdl: i32) -> i32 {
    let mut code: i32 = (0 as i32);
    let mut result: i32 = gsi_query_flow_control_state_ee(((gsi_chan_hdl) as u32), (0 as u32), ((1 as i32)) != 0, (((&raw mut (code))) as *mut i32));
    if ((result) == ((0 as i32))) {
        code = (0 as i32);
        result = gsi_flow_control_ee(((gsi_chan_hdl) as u32), ipa_get_ep_mapping_from_gsi(gsi_chan_hdl), (0 as u32), ((0 as i32)) != 0, ((1 as i32)) != 0, (((&raw mut (code))) as *mut i32));
        if ((result) == ((0 as i32))) {
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d flow control sussess ch %d code %d\n\0".as_ptr()) as *const u8), ((b"ipa3_remove_secondary_flow_ctrl\0".as_ptr()) as *const u8), (1204 as i32), gsi_chan_hdl, code);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d flow control sussess ch %d code %d\n\0".as_ptr()) as *const u8), ((b"ipa3_remove_secondary_flow_ctrl\0".as_ptr()) as *const u8), (1204 as i32), gsi_chan_hdl, code);
                        }
                    }
                }
            }
        } else {
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to flow control ch %d code %d\n\0".as_ptr()) as *const u8), ((b"ipa3_remove_secondary_flow_ctrl\0".as_ptr()) as *const u8), (1207 as i32), gsi_chan_hdl, code);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to flow control ch %d code %d\n\0".as_ptr()) as *const u8), ((b"ipa3_remove_secondary_flow_ctrl\0".as_ptr()) as *const u8), (1207 as i32), gsi_chan_hdl, code);
                        }
                    }
                }
            }
        }
    } else {
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to query flow control mode ch %d code %d\n\0".as_ptr()) as *const u8), ((b"ipa3_remove_secondary_flow_ctrl\0".as_ptr()) as *const u8), (1211 as i32), gsi_chan_hdl, code);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to query flow control mode ch %d code %d\n\0".as_ptr()) as *const u8), ((b"ipa3_remove_secondary_flow_ctrl\0".as_ptr()) as *const u8), (1211 as i32), gsi_chan_hdl, code);
                    }
                }
            }
        }
    }
    return result;
}

// source line 1216
unsafe extern "C" fn ipa3_stop_ul_chan_with_data_drain(mut qmi_req_id: u32, mut source_pipe_bitmask: u32, mut source_pipe_reg_idx: u32, mut should_force_clear: bool, mut clnt_hdl: u32, mut remove_delay: bool) -> i32 {
    let mut result: i32 = 0 as i32;
    let mut is_empty: bool = false;
    let mut i: i32 = 0 as i32;
    let mut stop_in_proc: bool = false;
    let mut ep: *mut ipa3_ep_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_ep_context);
    let mut ep_cfg_ctrl: ipa_ep_cfg_ctrl = core::mem::zeroed::<ipa_ep_cfg_ctrl>();
    let mut ep_ctrl_scnd: ipahal_ep_cfg_ctrl_scnd = core::mem::zeroed::<ipahal_ep_cfg_ctrl_scnd>();
    '__lbl_exit: {
        '__lbl_disable_force_clear_and_exit: {
            is_empty = ((0 as i32)) != 0;
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d entry\n\0".as_ptr()) as *const u8), ((b"ipa3_stop_ul_chan_with_data_drain\0".as_ptr()) as *const u8), (1227 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d entry\n\0".as_ptr()) as *const u8), ((b"ipa3_stop_ul_chan_with_data_drain\0".as_ptr()) as *const u8), (1227 as i32));
                        }
                    }
                }
            }
            if ((((clnt_hdl) >= ((*(ipa3_ctx)).ipa_num_pipes))) || (((((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((clnt_hdl) as isize))).valid) == ((0 as i32))))) {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d Bad parameter.\n\0".as_ptr()) as *const u8), ((b"ipa3_stop_ul_chan_with_data_drain\0".as_ptr()) as *const u8), (1231 as i32)) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Bad parameter.\n\0".as_ptr()) as *const u8), ((b"ipa3_stop_ul_chan_with_data_drain\0".as_ptr()) as *const u8), (1231 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Bad parameter.\n\0".as_ptr()) as *const u8), ((b"ipa3_stop_ul_chan_with_data_drain\0".as_ptr()) as *const u8), (1231 as i32));
                            }
                        }
                    }
                }
                return ((22 as i32)).wrapping_neg();
            }
            ep = (((((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((clnt_hdl) as isize))) as *mut ipa3_ep_context);
            result = ipa3_xdci_stop_gsi_ch_brute_force(clnt_hdl, (((&raw mut (stop_in_proc))) as *mut bool));
            if (result) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d fail to stop UL channel - hdl=%d clnt=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_stop_ul_chan_with_data_drain\0".as_ptr()) as *const u8), (1242 as i32), clnt_hdl, (*(ep)).client) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to stop UL channel - hdl=%d clnt=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_stop_ul_chan_with_data_drain\0".as_ptr()) as *const u8), (1242 as i32), clnt_hdl, (*(ep)).client);
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to stop UL channel - hdl=%d clnt=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_stop_ul_chan_with_data_drain\0".as_ptr()) as *const u8), (1242 as i32), clnt_hdl, (*(ep)).client);
                            }
                        }
                    }
                }
                break '__lbl_exit;
            }
            if (!(stop_in_proc)) {
                break '__lbl_exit;
            }
            if (((((((remove_delay) as i32)) != 0) && ((((((*(ep)).ep_delay_set) as i32)) == ((1 as i32)))))) && ((!(stop_in_proc)))) {
                memset((((((&raw mut (ep_cfg_ctrl))) as *mut ipa_ep_cfg_ctrl)) as *mut core::ffi::c_void), (0 as i32), (2u64));
                (ep_cfg_ctrl).ipa_ep_delay = ((0 as i32)) != 0;
                result = ipa_cfg_ep_ctrl(clnt_hdl, (((((&raw mut (ep_cfg_ctrl))) as *mut ipa_ep_cfg_ctrl)) as *const ipa_ep_cfg_ctrl));
                if (result) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d client (ep: %d) failed to remove delay result=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_stop_ul_chan_with_data_drain\0".as_ptr()) as *const u8), (1257 as i32), clnt_hdl, result) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d client (ep: %d) failed to remove delay result=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_stop_ul_chan_with_data_drain\0".as_ptr()) as *const u8), (1257 as i32), clnt_hdl, result);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d client (ep: %d) failed to remove delay result=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_stop_ul_chan_with_data_drain\0".as_ptr()) as *const u8), (1257 as i32), clnt_hdl, result);
                                }
                            }
                        }
                    }
                } else {
                    {
                        (0 as i32);
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d client (ep: %d) delay removed\n\0".as_ptr()) as *const u8), ((b"ipa3_stop_ul_chan_with_data_drain\0".as_ptr()) as *const u8), (1260 as i32), clnt_hdl);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d client (ep: %d) delay removed\n\0".as_ptr()) as *const u8), ((b"ipa3_stop_ul_chan_with_data_drain\0".as_ptr()) as *const u8), (1260 as i32), clnt_hdl);
                                }
                            }
                        }
                    }
                    (*(ep)).ep_delay_set = ((0 as i32)) != 0;
                }
            }
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((50 as i32)))) { break '__kf_loop_1; }
                    result = ipa3_is_xdci_channel_empty(ep, (((&raw mut (is_empty))) as *mut bool));
                    if (result) != 0 {
                        break '__lbl_exit;
                    }
                    if is_empty {
                        break '__kf_loop_1;
                    }
                    udelay((((20 as i32)) as u64));
                }
            }
            if is_empty {
                result = ipa3_xdci_stop_gsi_ch_brute_force(clnt_hdl, (((&raw mut (stop_in_proc))) as *mut bool));
                if (result) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d fail to stop UL channel - hdl=%d clnt=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_stop_ul_chan_with_data_drain\0".as_ptr()) as *const u8), (1280 as i32), clnt_hdl, (*(ep)).client) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to stop UL channel - hdl=%d clnt=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_stop_ul_chan_with_data_drain\0".as_ptr()) as *const u8), (1280 as i32), clnt_hdl, (*(ep)).client);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to stop UL channel - hdl=%d clnt=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_stop_ul_chan_with_data_drain\0".as_ptr()) as *const u8), (1280 as i32), clnt_hdl, (*(ep)).client);
                                }
                            }
                        }
                    }
                    break '__lbl_exit;
                }
                if (!(stop_in_proc)) {
                    break '__lbl_exit;
                }
            }
            if (((((should_force_clear) as i32)) != 0) && ((((((*(ep)).client) < ((((134 as i32)) as u32)))) && ((((((*(ep)).client) & ((((1 as i32)) as u32)))) == ((0 as u32))))))) {
                result = ipa3_enable_force_clear(qmi_req_id, ((0 as i32)) != 0, source_pipe_bitmask, source_pipe_reg_idx);
                if (result) != 0 {
                    ep_ctrl_scnd = { let mut __init: ipahal_ep_cfg_ctrl_scnd = core::mem::zeroed();
__init.endp_delay = ((0 as i32)) != 0;
__init };
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d failed to force clear %d, remove delay from SCND reg\n\0".as_ptr()) as *const u8), ((b"ipa3_stop_ul_chan_with_data_drain\0".as_ptr()) as *const u8), (1299 as i32), result) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to force clear %d, remove delay from SCND reg\n\0".as_ptr()) as *const u8), ((b"ipa3_stop_ul_chan_with_data_drain\0".as_ptr()) as *const u8), (1299 as i32), result);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to force clear %d, remove delay from SCND reg\n\0".as_ptr()) as *const u8), ((b"ipa3_stop_ul_chan_with_data_drain\0".as_ptr()) as *const u8), (1299 as i32), result);
                                }
                            }
                        }
                    }
                    if (*(ipa3_ctx)).ipa_endp_delay_wa_v2 {
                        ipa3_remove_secondary_flow_ctrl((((*(ep)).gsi_chan_hdl) as i32));
                    } else {
                        (ep_ctrl_scnd).endp_delay = ((0 as i32)) != 0;
                        ipahal_write_reg_n_fields((((50 as i32)) as u32), clnt_hdl, (((((&raw mut (ep_ctrl_scnd))) as *mut ipahal_ep_cfg_ctrl_scnd)) as *const core::ffi::c_void));
                    }
                }
            }
            {
                i = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((50 as i32)))) { break '__kf_loop_2; }
                    result = ipa3_is_xdci_channel_empty(ep, (((&raw mut (is_empty))) as *mut bool));
                    if (result) != 0 {
                        break '__lbl_disable_force_clear_and_exit;
                    }
                    if is_empty {
                        break '__kf_loop_2;
                    }
                    udelay((((20 as i32)) as u64));
                }
            }
            result = ipa3_xdci_stop_gsi_ch_brute_force(clnt_hdl, (((&raw mut (stop_in_proc))) as *mut bool));
            if (result) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d fail to stop UL channel - hdl=%d clnt=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_stop_ul_chan_with_data_drain\0".as_ptr()) as *const u8), (1326 as i32), clnt_hdl, (*(ep)).client) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to stop UL channel - hdl=%d clnt=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_stop_ul_chan_with_data_drain\0".as_ptr()) as *const u8), (1326 as i32), clnt_hdl, (*(ep)).client);
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to stop UL channel - hdl=%d clnt=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_stop_ul_chan_with_data_drain\0".as_ptr()) as *const u8), (1326 as i32), clnt_hdl, (*(ep)).client);
                            }
                        }
                    }
                }
                ipa_assert();
                break '__lbl_disable_force_clear_and_exit;
            }
            result = (if (((stop_in_proc) as i32)) != 0 { ((14 as i32)).wrapping_neg() } else { (0 as i32) });
        } // label: disable_force_clear_and_exit
        if should_force_clear {
            ipa3_disable_force_clear(qmi_req_id);
        }
    } // label: exit
    if (((((((remove_delay) as i32)) != 0) && ((((((*(ep)).ep_delay_set) as i32)) == ((1 as i32)))))) && ((!(stop_in_proc)))) {
        memset((((((&raw mut (ep_cfg_ctrl))) as *mut ipa_ep_cfg_ctrl)) as *mut core::ffi::c_void), (0 as i32), (2u64));
        (ep_cfg_ctrl).ipa_ep_delay = ((0 as i32)) != 0;
        result = ipa_cfg_ep_ctrl(clnt_hdl, (((((&raw mut (ep_cfg_ctrl))) as *mut ipa_ep_cfg_ctrl)) as *const ipa_ep_cfg_ctrl));
        if (result) != 0 {
            {
                { {
}
_printk(((b"\x013ipa %s:%d client (ep: %d) failed to remove delay result=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_stop_ul_chan_with_data_drain\0".as_ptr()) as *const u8), (1344 as i32), clnt_hdl, result) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d client (ep: %d) failed to remove delay result=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_stop_ul_chan_with_data_drain\0".as_ptr()) as *const u8), (1344 as i32), clnt_hdl, result);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d client (ep: %d) failed to remove delay result=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_stop_ul_chan_with_data_drain\0".as_ptr()) as *const u8), (1344 as i32), clnt_hdl, result);
                        }
                    }
                }
            }
        } else {
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d client (ep: %d) delay removed\n\0".as_ptr()) as *const u8), ((b"ipa3_stop_ul_chan_with_data_drain\0".as_ptr()) as *const u8), (1347 as i32), clnt_hdl);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d client (ep: %d) delay removed\n\0".as_ptr()) as *const u8), ((b"ipa3_stop_ul_chan_with_data_drain\0".as_ptr()) as *const u8), (1347 as i32), clnt_hdl);
                        }
                    }
                }
            }
            (*(ep)).ep_delay_set = ((0 as i32)) != 0;
        }
    }
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa3_stop_ul_chan_with_data_drain\0".as_ptr()) as *const u8), (1351 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa3_stop_ul_chan_with_data_drain\0".as_ptr()) as *const u8), (1351 as i32));
                }
            }
        }
    }
    return result;
    0 as i32
}

// source line 1361
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_set_reset_client_prod_pipe_delay(mut set_reset: bool, mut client: u32) -> i32 {
    let mut result: i32 = (0 as i32);
    let mut pipe_idx: i32 = 0 as i32;
    let mut ep: *mut ipa3_ep_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_ep_context);
    let mut ep_ctrl: ipa_ep_cfg_ctrl = core::mem::zeroed::<ipa_ep_cfg_ctrl>();
    memset((((((&raw mut (ep_ctrl))) as *mut ipa_ep_cfg_ctrl)) as *mut core::ffi::c_void), (0 as i32), (2u64));
    (ep_ctrl).ipa_ep_delay = set_reset;
    if ((((client) < ((((134 as i32)) as u32)))) && (((((client) & ((((1 as i32)) as u32)))) == ((((1 as i32)) as u32))))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d client (%d) not PROD\n\0".as_ptr()) as *const u8), ((b"ipa3_set_reset_client_prod_pipe_delay\0".as_ptr()) as *const u8), (1373 as i32), client) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d client (%d) not PROD\n\0".as_ptr()) as *const u8), ((b"ipa3_set_reset_client_prod_pipe_delay\0".as_ptr()) as *const u8), (1373 as i32), client);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d client (%d) not PROD\n\0".as_ptr()) as *const u8), ((b"ipa3_set_reset_client_prod_pipe_delay\0".as_ptr()) as *const u8), (1373 as i32), client);
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    pipe_idx = ipa_get_ep_mapping(client);
    if ((pipe_idx) == (((1 as i32)).wrapping_neg())) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d client (%d) not valid\n\0".as_ptr()) as *const u8), ((b"ipa3_set_reset_client_prod_pipe_delay\0".as_ptr()) as *const u8), (1380 as i32), client) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d client (%d) not valid\n\0".as_ptr()) as *const u8), ((b"ipa3_set_reset_client_prod_pipe_delay\0".as_ptr()) as *const u8), (1380 as i32), client);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d client (%d) not valid\n\0".as_ptr()) as *const u8), ((b"ipa3_set_reset_client_prod_pipe_delay\0".as_ptr()) as *const u8), (1380 as i32), client);
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    ep = (((((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((pipe_idx) as isize))) as *mut ipa3_ep_context);
    client_lock_unlock_cb(client, ((1 as i32)) != 0);
    if ((((*(ep)).valid) != 0) && (((((*(ep)).skip_ep_cfg) as i32)) != 0)) {
        (*(ep)).ep_delay_set = (ep_ctrl).ipa_ep_delay;
        result = ipa_cfg_ep_ctrl(((pipe_idx) as u32), (((((&raw mut (ep_ctrl))) as *mut ipa_ep_cfg_ctrl)) as *const ipa_ep_cfg_ctrl));
        if (result) != 0 {
            { {
}
_printk(((b"\x013ipa %s:%d client (ep: %d) failed result=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_set_reset_client_prod_pipe_delay\0".as_ptr()) as *const u8), (1393 as i32), pipe_idx, result) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d client (ep: %d) failed result=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_set_reset_client_prod_pipe_delay\0".as_ptr()) as *const u8), (1393 as i32), pipe_idx, result);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d client (ep: %d) failed result=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_set_reset_client_prod_pipe_delay\0".as_ptr()) as *const u8), (1393 as i32), pipe_idx, result);
                    }
                }
            }
        } else {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d client (ep: %d) success\n\0".as_ptr()) as *const u8), ((b"ipa3_set_reset_client_prod_pipe_delay\0".as_ptr()) as *const u8), (1395 as i32), pipe_idx);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d client (ep: %d) success\n\0".as_ptr()) as *const u8), ((b"ipa3_set_reset_client_prod_pipe_delay\0".as_ptr()) as *const u8), (1395 as i32), pipe_idx);
                    }
                }
            }
        }
    }
    client_lock_unlock_cb(client, ((0 as i32)) != 0);
    return result;
}

// source line 1401
unsafe extern "C" fn ipa3_get_teth_port_status(mut client: u32) -> bool {
    let mut client_cb: u32 = ipa_get_client_cb_type(client);
    if ((client_cb) == ((((2 as i32)) as u32))) {
        return ((0 as i32)) != 0;
    }
    if ((*((((&raw mut (*(ipa3_ctx)).get_teth_port_state)) as *mut Option<unsafe extern "C" fn() -> bool>)).wrapping_offset((client_cb) as isize))).is_some() {
        return (((*((((&raw mut (*(ipa3_ctx)).get_teth_port_state)) as *mut Option<unsafe extern "C" fn() -> bool>)).wrapping_offset((client_cb) as isize))).unwrap_unchecked())();
    }
    return ((0 as i32)) != 0;
}

// source line 1417
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_start_stop_client_prod_gsi_chnl(mut client: u32, mut start_chnl: bool) -> i32 {
    let mut result: i32 = (0 as i32);
    let mut pipe_idx: i32 = 0 as i32;
    let mut ep: *mut ipa3_ep_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_ep_context);
    let mut code: i32 = (0 as i32);
    if ((((client) < ((((134 as i32)) as u32)))) && (((((client) & ((((1 as i32)) as u32)))) == ((((1 as i32)) as u32))))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d client (%d) not PROD\n\0".as_ptr()) as *const u8), ((b"ipa3_start_stop_client_prod_gsi_chnl\0".as_ptr()) as *const u8), (1426 as i32), client) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d client (%d) not PROD\n\0".as_ptr()) as *const u8), ((b"ipa3_start_stop_client_prod_gsi_chnl\0".as_ptr()) as *const u8), (1426 as i32), client);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d client (%d) not PROD\n\0".as_ptr()) as *const u8), ((b"ipa3_start_stop_client_prod_gsi_chnl\0".as_ptr()) as *const u8), (1426 as i32), client);
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    pipe_idx = ipa_get_ep_mapping(client);
    if ((pipe_idx) == (((1 as i32)).wrapping_neg())) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d client (%d) not valid\n\0".as_ptr()) as *const u8), ((b"ipa3_start_stop_client_prod_gsi_chnl\0".as_ptr()) as *const u8), (1433 as i32), client) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d client (%d) not valid\n\0".as_ptr()) as *const u8), ((b"ipa3_start_stop_client_prod_gsi_chnl\0".as_ptr()) as *const u8), (1433 as i32), client);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d client (%d) not valid\n\0".as_ptr()) as *const u8), ((b"ipa3_start_stop_client_prod_gsi_chnl\0".as_ptr()) as *const u8), (1433 as i32), client);
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    client_lock_unlock_cb(client, ((1 as i32)) != 0);
    ep = (((((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((pipe_idx) as isize))) as *mut ipa3_ep_context);
    if ((((((((*(ep)).valid) != 0) && (((((*(ep)).skip_ep_cfg) as i32)) != 0))) && ((((ipa3_get_teth_port_status(client)) as i32)) != 0))) && ((!((ipa3_is_mhip_offload_enabled()) != 0)))) {
        if start_chnl {
            result = ipa3_start_gsi_channel(((pipe_idx) as u32));
            result = gsi_enable_flow_control_ee((((*(ep)).gsi_chan_hdl) as u32), (0 as u32), (((&raw mut (code))) as *mut i32));
            if ((result) == ((0 as i32))) {
                {
                    (0 as i32);
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d flow control success ch %lu code %d\n\0".as_ptr()) as *const u8), ((b"ipa3_start_stop_client_prod_gsi_chnl\0".as_ptr()) as *const u8), (1447 as i32), (*(ep)).gsi_chan_hdl, code);
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d flow control success ch %lu code %d\n\0".as_ptr()) as *const u8), ((b"ipa3_start_stop_client_prod_gsi_chnl\0".as_ptr()) as *const u8), (1447 as i32), (*(ep)).gsi_chan_hdl, code);
                            }
                        }
                    }
                }
            } else {
                {
                    (0 as i32);
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to flow control ch %lu code %d\n\0".as_ptr()) as *const u8), ((b"ipa3_start_stop_client_prod_gsi_chnl\0".as_ptr()) as *const u8), (1450 as i32), (*(ep)).gsi_chan_hdl, code);
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to flow control ch %lu code %d\n\0".as_ptr()) as *const u8), ((b"ipa3_start_stop_client_prod_gsi_chnl\0".as_ptr()) as *const u8), (1450 as i32), (*(ep)).gsi_chan_hdl, code);
                            }
                        }
                    }
                }
            }
        } else {
            result = ipa_stop_gsi_channel(((pipe_idx) as u32));
        }
    }
    client_lock_unlock_cb(client, ((0 as i32)) != 0);
    return result;
}

// source line 1458
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_set_reset_client_cons_pipe_sus_holb(mut set_reset: bool, mut client: u32) -> i32 {
    let mut pipe_idx: i32 = 0 as i32;
    let mut ep: *mut ipa3_ep_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_ep_context);
    let mut ep_suspend: ipa_ep_cfg_ctrl = core::mem::zeroed::<ipa_ep_cfg_ctrl>();
    let mut ep_holb: ipa_ep_cfg_holb = core::mem::zeroed::<ipa_ep_cfg_holb>();
    memset((((((&raw mut (ep_suspend))) as *mut ipa_ep_cfg_ctrl)) as *mut core::ffi::c_void), (0 as i32), (2u64));
    memset((((((&raw mut (ep_holb))) as *mut ipa_ep_cfg_holb)) as *mut core::ffi::c_void), (0 as i32), (16u64));
    (ep_suspend).ipa_ep_suspend = set_reset;
    (ep_holb).tmr_val = (0 as u32);
    (ep_holb).en = ((set_reset) as u16);
    if ((((client) < ((((134 as i32)) as u32)))) && (((((client) & ((((1 as i32)) as u32)))) == ((0 as u32))))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d client (%d) not CONS\n\0".as_ptr()) as *const u8), ((b"ipa3_set_reset_client_cons_pipe_sus_holb\0".as_ptr()) as *const u8), (1474 as i32), client) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d client (%d) not CONS\n\0".as_ptr()) as *const u8), ((b"ipa3_set_reset_client_cons_pipe_sus_holb\0".as_ptr()) as *const u8), (1474 as i32), client);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d client (%d) not CONS\n\0".as_ptr()) as *const u8), ((b"ipa3_set_reset_client_cons_pipe_sus_holb\0".as_ptr()) as *const u8), (1474 as i32), client);
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    pipe_idx = ipa_get_ep_mapping(client);
    if ((pipe_idx) == (((1 as i32)).wrapping_neg())) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d client (%d) not valid\n\0".as_ptr()) as *const u8), ((b"ipa3_set_reset_client_cons_pipe_sus_holb\0".as_ptr()) as *const u8), (1481 as i32), client) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d client (%d) not valid\n\0".as_ptr()) as *const u8), ((b"ipa3_set_reset_client_cons_pipe_sus_holb\0".as_ptr()) as *const u8), (1481 as i32), client);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d client (%d) not valid\n\0".as_ptr()) as *const u8), ((b"ipa3_set_reset_client_cons_pipe_sus_holb\0".as_ptr()) as *const u8), (1481 as i32), client);
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    ep = (((((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((pipe_idx) as isize))) as *mut ipa3_ep_context);
    client_lock_unlock_cb(client, ((1 as i32)) != 0);
    if ((((*(ep)).valid) != 0) && (((((*(ep)).skip_ep_cfg) as i32)) != 0)) {
        if (((*(ipa3_ctx)).ipa_hw_type) < ((((14 as i32)) as u32))) {
            ipahal_write_reg_n_fields((((49 as i32)) as u32), ((pipe_idx) as u32), (((((&raw mut (ep_suspend))) as *mut ipa_ep_cfg_ctrl)) as *const core::ffi::c_void));
        }
        ipahal_write_reg_n_fields((((53 as i32)) as u32), ((pipe_idx) as u32), (((((&raw mut (ep_holb))) as *mut ipa_ep_cfg_holb)) as *const core::ffi::c_void));
        ipahal_write_reg_n_fields((((52 as i32)) as u32), ((pipe_idx) as u32), (((((&raw mut (ep_holb))) as *mut ipa_ep_cfg_holb)) as *const core::ffi::c_void));
        if (((*(ipa3_ctx)).ipa_hw_type) >= ((((14 as i32)) as u32))) {
            ipahal_write_reg_n_fields((((52 as i32)) as u32), ((pipe_idx) as u32), (((((&raw mut (ep_holb))) as *mut ipa_ep_cfg_holb)) as *const core::ffi::c_void));
        }
    }
    client_lock_unlock_cb(client, ((0 as i32)) != 0);
    return (0 as i32);
}

// source line 1518
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_xdci_ep_delay_rm(mut clnt_hdl: u32) {
    let mut ep: *mut ipa3_ep_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_ep_context);
    let mut ep_cfg_ctrl: ipa_ep_cfg_ctrl = core::mem::zeroed::<ipa_ep_cfg_ctrl>();
    let mut result: i32 = 0 as i32;
    if ((((clnt_hdl) >= ((*(ipa3_ctx)).ipa_num_pipes))) || (((((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((clnt_hdl) as isize))).valid) == ((0 as i32))))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d bad parm.\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_ep_delay_rm\0".as_ptr()) as *const u8), (1526 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d bad parm.\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_ep_delay_rm\0".as_ptr()) as *const u8), (1526 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d bad parm.\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_ep_delay_rm\0".as_ptr()) as *const u8), (1526 as i32));
                    }
                }
            }
        }
        return;
    }
    ep = (((((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((clnt_hdl) as isize))) as *mut ipa3_ep_context);
    if (*(ep)).ep_delay_set {
        memset((((((&raw mut (ep_cfg_ctrl))) as *mut ipa_ep_cfg_ctrl)) as *mut core::ffi::c_void), (0 as i32), (2u64));
        (ep_cfg_ctrl).ipa_ep_delay = ((0 as i32)) != 0;
        if (!((*(ep)).keep_ipa_awake)) {
            let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
            (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *mut u8) });
            (log_info).line = (1539 as i32);
            (log_info).r#type = (0 as u32);
            (log_info).id_string = (if ((((ipa3_get_client_mapping(((clnt_hdl) as i32))) < ((0 as u32)))) || (((ipa3_get_client_mapping(((clnt_hdl) as i32))) >= ((((134 as i32)) as u32))))) { ((b"Invalid Client\0".as_ptr()) as *const u8) } else { (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((ipa3_get_client_mapping(((clnt_hdl) as i32))) as isize)) });
            ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
        }
        result = ipa_cfg_ep_ctrl(clnt_hdl, (((((&raw mut (ep_cfg_ctrl))) as *mut ipa_ep_cfg_ctrl)) as *const ipa_ep_cfg_ctrl));
        if (!((*(ep)).keep_ipa_awake)) {
            let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
            (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *mut u8) });
            (log_info).line = (1546 as i32);
            (log_info).r#type = (0 as u32);
            (log_info).id_string = (if ((((ipa3_get_client_mapping(((clnt_hdl) as i32))) < ((0 as u32)))) || (((ipa3_get_client_mapping(((clnt_hdl) as i32))) >= ((((134 as i32)) as u32))))) { ((b"Invalid Client\0".as_ptr()) as *const u8) } else { (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((ipa3_get_client_mapping(((clnt_hdl) as i32))) as isize)) });
            ipa3_dec_client_disable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
        }
        if (result) != 0 {
            {
                { {
}
_printk(((b"\x013ipa %s:%d client (ep: %d) failed to remove delay result=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_ep_delay_rm\0".as_ptr()) as *const u8), (1551 as i32), clnt_hdl, result) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d client (ep: %d) failed to remove delay result=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_ep_delay_rm\0".as_ptr()) as *const u8), (1551 as i32), clnt_hdl, result);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d client (ep: %d) failed to remove delay result=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_ep_delay_rm\0".as_ptr()) as *const u8), (1551 as i32), clnt_hdl, result);
                        }
                    }
                }
            }
        } else {
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d client (ep: %d) delay removed\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_ep_delay_rm\0".as_ptr()) as *const u8), (1554 as i32), clnt_hdl);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d client (ep: %d) delay removed\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_ep_delay_rm\0".as_ptr()) as *const u8), (1554 as i32), clnt_hdl);
                        }
                    }
                }
            }
            (*(ep)).ep_delay_set = ((0 as i32)) != 0;
        }
    }
}

// source line 1561
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_xdci_disconnect(mut clnt_hdl: u32, mut should_force_clear: bool, mut qmi_req_id: u32) -> i32 {
    let mut ep: *mut ipa3_ep_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_ep_context);
    let mut ep_cfg_ctrl: ipa_ep_cfg_ctrl = core::mem::zeroed::<ipa_ep_cfg_ctrl>();
    let mut result: i32 = 0 as i32;
    let mut source_pipe_bitmask: u32 = 0 as u32;
    let mut source_pipe_reg_idx: u32 = 0 as u32;
    let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut __ret_warn_on: i32 = 0 as i32;
    let mut log_info__1: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut log_info__2: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    '__lbl_stop_chan_fail: {
        source_pipe_bitmask = (0 as u32);
        source_pipe_reg_idx = (0 as u32);
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d entry\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_disconnect\0".as_ptr()) as *const u8), (1569 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d entry\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_disconnect\0".as_ptr()) as *const u8), (1569 as i32));
                    }
                }
            }
        }
        if ((((clnt_hdl) >= ((*(ipa3_ctx)).ipa_num_pipes))) || (((((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((clnt_hdl) as isize))).valid) == ((0 as i32))))) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d Bad parameter.\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_disconnect\0".as_ptr()) as *const u8), (1572 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Bad parameter.\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_disconnect\0".as_ptr()) as *const u8), (1572 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Bad parameter.\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_disconnect\0".as_ptr()) as *const u8), (1572 as i32));
                        }
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        ep = (((((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((clnt_hdl) as isize))) as *mut ipa3_ep_context);
        if (!((*(ep)).keep_ipa_awake)) {
            (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *mut u8) });
            (log_info).line = (1579 as i32);
            (log_info).r#type = (0 as u32);
            (log_info).id_string = (if ((((ipa3_get_client_mapping(((clnt_hdl) as i32))) < ((0 as u32)))) || (((ipa3_get_client_mapping(((clnt_hdl) as i32))) >= ((((134 as i32)) as u32))))) { ((b"Invalid Client\0".as_ptr()) as *const u8) } else { (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((ipa3_get_client_mapping(((clnt_hdl) as i32))) as isize)) });
            ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
        }
        ipa3_disable_data_path(clnt_hdl);
        if (!((((((*(ep)).client) < ((((134 as i32)) as u32)))) && ((((((*(ep)).client) & ((((1 as i32)) as u32)))) == ((((1 as i32)) as u32))))))) {
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Stopping PROD channel - hdl=%d clnt=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_disconnect\0".as_ptr()) as *const u8), (1585 as i32), clnt_hdl, (*(ep)).client);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Stopping PROD channel - hdl=%d clnt=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_disconnect\0".as_ptr()) as *const u8), (1585 as i32), clnt_hdl, (*(ep)).client);
                        }
                    }
                }
            }
            source_pipe_bitmask = ipahal_get_ep_bit(clnt_hdl);
            source_pipe_reg_idx = ipahal_get_ep_reg_idx(clnt_hdl);
            result = ipa3_stop_ul_chan_with_data_drain(qmi_req_id, source_pipe_bitmask, source_pipe_reg_idx, should_force_clear, clnt_hdl, ((1 as i32)) != 0);
            if (result) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d Fail to stop UL channel with data drain\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_disconnect\0".as_ptr()) as *const u8), (1592 as i32)) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Fail to stop UL channel with data drain\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_disconnect\0".as_ptr()) as *const u8), (1592 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Fail to stop UL channel with data drain\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_disconnect\0".as_ptr()) as *const u8), (1592 as i32));
                            }
                        }
                    }
                }
                { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipa_client_59();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
                break '__lbl_stop_chan_fail;
            }
        } else {
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Stopping CONS channel - hdl=%d clnt=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_disconnect\0".as_ptr()) as *const u8), (1598 as i32), clnt_hdl, (*(ep)).client);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Stopping CONS channel - hdl=%d clnt=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_disconnect\0".as_ptr()) as *const u8), (1598 as i32), clnt_hdl, (*(ep)).client);
                        }
                    }
                }
            }
            result = ipa_stop_gsi_channel(clnt_hdl);
            if (result) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d Error stopping channel (CONS client): %d\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_disconnect\0".as_ptr()) as *const u8), (1602 as i32), result) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Error stopping channel (CONS client): %d\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_disconnect\0".as_ptr()) as *const u8), (1602 as i32), result);
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Error stopping channel (CONS client): %d\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_disconnect\0".as_ptr()) as *const u8), (1602 as i32), result);
                            }
                        }
                    }
                }
                break '__lbl_stop_chan_fail;
            }
            if (((*(ipa3_ctx)).ipa_hw_type) < ((((14 as i32)) as u32))) {
                memset((((((&raw mut (ep_cfg_ctrl))) as *mut ipa_ep_cfg_ctrl)) as *mut core::ffi::c_void), (0 as i32), (2u64));
                (ep_cfg_ctrl).ipa_ep_suspend = ((0 as i32)) != 0;
                ipa_cfg_ep_ctrl(clnt_hdl, (((((&raw mut (ep_cfg_ctrl))) as *mut ipa_ep_cfg_ctrl)) as *const ipa_ep_cfg_ctrl));
            }
        }
        {
            (log_info__1).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *mut u8) });
            (log_info__1).line = (1612 as i32);
            (log_info__1).r#type = (0 as u32);
            (log_info__1).id_string = (if ((((ipa3_get_client_mapping(((clnt_hdl) as i32))) < ((0 as u32)))) || (((ipa3_get_client_mapping(((clnt_hdl) as i32))) >= ((((134 as i32)) as u32))))) { ((b"Invalid Client\0".as_ptr()) as *const u8) } else { (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((ipa3_get_client_mapping(((clnt_hdl) as i32))) as isize)) });
            ipa3_dec_client_disable_clks((((&raw mut (log_info__1))) as *mut ipa_active_client_logging_info));
        }
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_disconnect\0".as_ptr()) as *const u8), (1614 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_disconnect\0".as_ptr()) as *const u8), (1614 as i32));
                    }
                }
            }
        }
        return (0 as i32);
    } // label: stop_chan_fail
    if (!((*(ep)).keep_ipa_awake)) {
        (log_info__2).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *mut u8) });
        (log_info__2).line = (1619 as i32);
        (log_info__2).r#type = (0 as u32);
        (log_info__2).id_string = (if ((((ipa3_get_client_mapping(((clnt_hdl) as i32))) < ((0 as u32)))) || (((ipa3_get_client_mapping(((clnt_hdl) as i32))) >= ((((134 as i32)) as u32))))) { ((b"Invalid Client\0".as_ptr()) as *const u8) } else { (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((ipa3_get_client_mapping(((clnt_hdl) as i32))) as isize)) });
        ipa3_dec_client_disable_clks((((&raw mut (log_info__2))) as *mut ipa_active_client_logging_info));
    }
    return result;
    0 as i32
}

// source line 1624
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_release_gsi_channel(mut clnt_hdl: u32) -> i32 {
    let mut ep: *mut ipa3_ep_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_ep_context);
    let mut result: i32 = 0 as i32;
    let mut gsi_res: u32 = 0 as u32;
    let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut log_info__1: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut log_info__2: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    '__lbl_dealloc_chan_fail: {
        result = ((14 as i32)).wrapping_neg();
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d entry\n\0".as_ptr()) as *const u8), ((b"ipa3_release_gsi_channel\0".as_ptr()) as *const u8), (1630 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d entry\n\0".as_ptr()) as *const u8), ((b"ipa3_release_gsi_channel\0".as_ptr()) as *const u8), (1630 as i32));
                    }
                }
            }
        }
        if ((((clnt_hdl) >= ((*(ipa3_ctx)).ipa_num_pipes))) || (((((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((clnt_hdl) as isize))).valid) == ((0 as i32))))) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d Bad parameter.\n\0".as_ptr()) as *const u8), ((b"ipa3_release_gsi_channel\0".as_ptr()) as *const u8), (1633 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Bad parameter.\n\0".as_ptr()) as *const u8), ((b"ipa3_release_gsi_channel\0".as_ptr()) as *const u8), (1633 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Bad parameter.\n\0".as_ptr()) as *const u8), ((b"ipa3_release_gsi_channel\0".as_ptr()) as *const u8), (1633 as i32));
                        }
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        ep = (((((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((clnt_hdl) as isize))) as *mut ipa3_ep_context);
        if (!((*(ep)).keep_ipa_awake)) {
            (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *mut u8) });
            (log_info).line = (1640 as i32);
            (log_info).r#type = (0 as u32);
            (log_info).id_string = (if ((((ipa3_get_client_mapping(((clnt_hdl) as i32))) < ((0 as u32)))) || (((ipa3_get_client_mapping(((clnt_hdl) as i32))) >= ((((134 as i32)) as u32))))) { ((b"Invalid Client\0".as_ptr()) as *const u8) } else { (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((ipa3_get_client_mapping(((clnt_hdl) as i32))) as isize)) });
            ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
        }
        spin_lock((((&raw mut (*(ipa3_ctx)).disconnect_lock)) as *mut spinlock));
        atomic_set((((&raw mut (*(ep)).disconnect_in_progress)) as *mut atomic_t), (1 as i32));
        spin_unlock((((&raw mut (*(ipa3_ctx)).disconnect_lock)) as *mut spinlock));
        gsi_res = ((gsi_dealloc_channel((*(ep)).gsi_chan_hdl)) as u32);
        if ((gsi_res) != ((0 as u32))) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d Error deallocating channel: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_release_gsi_channel\0".as_ptr()) as *const u8), (1650 as i32), gsi_res) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Error deallocating channel: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_release_gsi_channel\0".as_ptr()) as *const u8), (1650 as i32), gsi_res);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Error deallocating channel: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_release_gsi_channel\0".as_ptr()) as *const u8), (1650 as i32), gsi_res);
                        }
                    }
                }
            }
            break '__lbl_dealloc_chan_fail;
        }
        gsi_res = ((gsi_dealloc_evt_ring((*(ep)).gsi_evt_ring_hdl)) as u32);
        if ((gsi_res) != ((0 as u32))) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d Error deallocating event: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_release_gsi_channel\0".as_ptr()) as *const u8), (1656 as i32), gsi_res) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Error deallocating event: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_release_gsi_channel\0".as_ptr()) as *const u8), (1656 as i32), gsi_res);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Error deallocating event: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_release_gsi_channel\0".as_ptr()) as *const u8), (1656 as i32), gsi_res);
                        }
                    }
                }
            }
            break '__lbl_dealloc_chan_fail;
        }
        if (((!((*(ep)).skip_ep_cfg))) && ((((((*(ep)).client) < ((((134 as i32)) as u32)))) && ((((((*(ep)).client) & ((((1 as i32)) as u32)))) == ((0 as u32))))))) {
            ipa3_delete_dflt_flt_rules(clnt_hdl);
        }
        if (!((*(ep)).keep_ipa_awake)) {
            (log_info__1).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *mut u8) });
            (log_info__1).line = (1664 as i32);
            (log_info__1).r#type = (0 as u32);
            (log_info__1).id_string = (if ((((ipa3_get_client_mapping(((clnt_hdl) as i32))) < ((0 as u32)))) || (((ipa3_get_client_mapping(((clnt_hdl) as i32))) >= ((((134 as i32)) as u32))))) { ((b"Invalid Client\0".as_ptr()) as *const u8) } else { (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((ipa3_get_client_mapping(((clnt_hdl) as i32))) as isize)) });
            ipa3_dec_client_disable_clks((((&raw mut (log_info__1))) as *mut ipa_active_client_logging_info));
        }
        spin_lock((((&raw mut (*(ipa3_ctx)).disconnect_lock)) as *mut spinlock));
        memset((((((((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((clnt_hdl) as isize))) as *mut ipa3_ep_context)) as *mut core::ffi::c_void), (0 as i32), (480u64));
        spin_unlock((((&raw mut (*(ipa3_ctx)).disconnect_lock)) as *mut spinlock));
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa3_release_gsi_channel\0".as_ptr()) as *const u8), (1670 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa3_release_gsi_channel\0".as_ptr()) as *const u8), (1670 as i32));
                    }
                }
            }
        }
        return (0 as i32);
    } // label: dealloc_chan_fail
    if (!((*(ep)).keep_ipa_awake)) {
        (log_info__2).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *mut u8) });
        (log_info__2).line = (1675 as i32);
        (log_info__2).r#type = (0 as u32);
        (log_info__2).id_string = (if ((((ipa3_get_client_mapping(((clnt_hdl) as i32))) < ((0 as u32)))) || (((ipa3_get_client_mapping(((clnt_hdl) as i32))) >= ((((134 as i32)) as u32))))) { ((b"Invalid Client\0".as_ptr()) as *const u8) } else { (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((ipa3_get_client_mapping(((clnt_hdl) as i32))) as isize)) });
        ipa3_dec_client_disable_clks((((&raw mut (log_info__2))) as *mut ipa_active_client_logging_info));
    }
    return result;
    0 as i32
}

// source line 1680
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_xdci_suspend(mut ul_clnt_hdl: u32, mut dl_clnt_hdl: u32, mut should_force_clear: bool, mut qmi_req_id: u32, mut is_dpl: bool) -> i32 {
    let mut ul_ep: *mut ipa3_ep_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_ep_context);
    let mut dl_ep: *mut ipa3_ep_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_ep_context);
    let mut result: i32 = 0 as i32;
    let mut source_pipe_bitmask: u32 = 0 as u32;
    let mut source_pipe_reg_idx: u32 = 0 as u32;
    let mut dl_data_pending: bool = false;
    let mut ul_data_pending: bool = false;
    let mut i: i32 = 0 as i32;
    let mut is_empty: bool = false;
    let mut ul_gsi_chan_info: gsi_chan_info = core::mem::zeroed::<gsi_chan_info>();
    let mut dl_gsi_chan_info: gsi_chan_info = core::mem::zeroed::<gsi_chan_info>();
    let mut aggr_active_bitmap: i32 = 0 as i32;
    let mut ep_cfg_ctrl: ipa_ep_cfg_ctrl = core::mem::zeroed::<ipa_ep_cfg_ctrl>();
    let mut holb_max_cnt: u32 = 0 as u32;
    let mut res: i32 = 0 as i32;
    let mut holb_cfg: ipa_ep_cfg_holb = core::mem::zeroed::<ipa_ep_cfg_holb>();
    let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut log_info__1: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut log_info__2: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    '__lbl_disable_clk_and_exit: {
        '__lbl_unsuspend_dl_and_exit: {
            '__lbl_start_dl_and_exit: {
                ul_ep = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_ep_context);
                result = ((14 as i32)).wrapping_neg();
                source_pipe_bitmask = (0 as u32);
                source_pipe_reg_idx = (0 as u32);
                dl_data_pending = ((1 as i32)) != 0;
                ul_data_pending = ((1 as i32)) != 0;
                is_empty = ((0 as i32)) != 0;
                aggr_active_bitmap = (0 as i32);
                holb_max_cnt = (((*(ipa3_ctx)).uc_ctx).holb_monitor).max_cnt_usb;
                res = (0 as i32);
                {
                    (0 as i32);
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d entry\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_suspend\0".as_ptr()) as *const u8), (1701 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d entry\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_suspend\0".as_ptr()) as *const u8), (1701 as i32));
                            }
                        }
                    }
                }
                if ((((((dl_clnt_hdl) >= ((*(ipa3_ctx)).ipa_num_pipes))) || (((((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((dl_clnt_hdl) as isize))).valid) == ((0 as i32)))))) || ((((!(is_dpl))) && (((((ul_clnt_hdl) >= ((*(ipa3_ctx)).ipa_num_pipes))) || (((((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ul_clnt_hdl) as isize))).valid) == ((0 as i32))))))))) {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d Bad parameter.\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_suspend\0".as_ptr()) as *const u8), (1706 as i32)) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Bad parameter.\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_suspend\0".as_ptr()) as *const u8), (1706 as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Bad parameter.\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_suspend\0".as_ptr()) as *const u8), (1706 as i32));
                                }
                            }
                        }
                    }
                    return ((22 as i32)).wrapping_neg();
                }
                dl_ep = (((((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((dl_clnt_hdl) as isize))) as *mut ipa3_ep_context);
                if (!(is_dpl)) {
                    ul_ep = (((((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ul_clnt_hdl) as isize))) as *mut ipa3_ep_context);
                }
                {
                    (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *mut u8) });
                    (log_info).line = (1713 as i32);
                    (log_info).r#type = (0 as u32);
                    (log_info).id_string = (if ((((ipa3_get_client_mapping(((dl_clnt_hdl) as i32))) < ((0 as u32)))) || (((ipa3_get_client_mapping(((dl_clnt_hdl) as i32))) >= ((((134 as i32)) as u32))))) { ((b"Invalid Client\0".as_ptr()) as *const u8) } else { (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((ipa3_get_client_mapping(((dl_clnt_hdl) as i32))) as isize)) });
                    ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
                }
                result = ipa3_get_gsi_chan_info((((&raw mut (dl_gsi_chan_info))) as *mut gsi_chan_info), (*(dl_ep)).gsi_chan_hdl);
                if (result) != 0 {
                    break '__lbl_disable_clk_and_exit;
                }
                if (!(is_dpl)) {
                    result = ipa3_get_gsi_chan_info((((&raw mut (ul_gsi_chan_info))) as *mut gsi_chan_info), (*(ul_ep)).gsi_chan_hdl);
                    if (result) != 0 {
                        break '__lbl_disable_clk_and_exit;
                    }
                }
                {
                    i = (0 as i32);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < ((50 as i32)))) { break '__kf_loop_1; }
                        if (((!(dl_data_pending))) && ((!(ul_data_pending)))) {
                            break '__kf_loop_1;
                        }
                        result = ipa3_is_xdci_channel_empty(dl_ep, (((&raw mut (is_empty))) as *mut bool));
                        if (result) != 0 {
                            break '__lbl_disable_clk_and_exit;
                        }
                        if (!(is_empty)) {
                            dl_data_pending = ((1 as i32)) != 0;
                            break '__kf_loop_1;
                        }
                        dl_data_pending = ((0 as i32)) != 0;
                        if (!(is_dpl)) {
                            result = ipa3_is_xdci_channel_empty(ul_ep, (((&raw mut (is_empty))) as *mut bool));
                            if (result) != 0 {
                                break '__lbl_disable_clk_and_exit;
                            }
                            ul_data_pending = (!(is_empty));
                        } else {
                            ul_data_pending = ((0 as i32)) != 0;
                        }
                        udelay((((20 as i32)) as u64));
                    }
                }
                if (!(dl_data_pending)) {
                    if (((*(ipa3_ctx)).ipa_hw_type) >= ((((21 as i32)) as u32))) {
                        aggr_active_bitmap = ((ipahal_read_ep_reg((((132 as i32)) as u32), dl_clnt_hdl)) as i32);
                    } else {
                        aggr_active_bitmap = ((ipahal_read_reg((((29 as i32)) as u32))) as i32);
                    }
                    if ipahal_test_ep_bit(((aggr_active_bitmap) as u32), dl_clnt_hdl) {
                        {
                            (0 as i32);
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d DL/DPL data pending due to open aggr. frame\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_suspend\0".as_ptr()) as *const u8), (1762 as i32));
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d DL/DPL data pending due to open aggr. frame\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_suspend\0".as_ptr()) as *const u8), (1762 as i32));
                                    }
                                }
                            }
                        }
                        dl_data_pending = ((1 as i32)) != 0;
                    }
                }
                if dl_data_pending {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d DL/DPL data pending, can't suspend\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_suspend\0".as_ptr()) as *const u8), (1767 as i32)) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d DL/DPL data pending, can't suspend\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_suspend\0".as_ptr()) as *const u8), (1767 as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d DL/DPL data pending, can't suspend\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_suspend\0".as_ptr()) as *const u8), (1767 as i32));
                                }
                            }
                        }
                    }
                    result = ((14 as i32)).wrapping_neg();
                    break '__lbl_disable_clk_and_exit;
                }
                if (((*(ipa3_ctx)).ipa_hw_type) < ((((14 as i32)) as u32))) {
                    memset((((((&raw mut (ep_cfg_ctrl))) as *mut ipa_ep_cfg_ctrl)) as *mut core::ffi::c_void), (0 as i32), (2u64));
                    (ep_cfg_ctrl).ipa_ep_suspend = ((1 as i32)) != 0;
                    ipa_cfg_ep_ctrl(dl_clnt_hdl, (((((&raw mut (ep_cfg_ctrl))) as *mut ipa_ep_cfg_ctrl)) as *const ipa_ep_cfg_ctrl));
                }
                result = ipa3_is_xdci_channel_empty(dl_ep, (((&raw mut (is_empty))) as *mut bool));
                if (result) != 0 {
                    break '__lbl_unsuspend_dl_and_exit;
                }
                if (!(is_empty)) {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d DL/DPL data pending, can't suspend\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_suspend\0".as_ptr()) as *const u8), (1787 as i32)) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d DL/DPL data pending, can't suspend\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_suspend\0".as_ptr()) as *const u8), (1787 as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d DL/DPL data pending, can't suspend\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_suspend\0".as_ptr()) as *const u8), (1787 as i32));
                                }
                            }
                        }
                    }
                    result = ((14 as i32)).wrapping_neg();
                    break '__lbl_unsuspend_dl_and_exit;
                }
                if (((((((*(dl_ep)).client) < ((((134 as i32)) as u32)))) && ((((((*(dl_ep)).client) & ((((1 as i32)) as u32)))) == ((((1 as i32)) as u32)))))) && ((!(is_dpl)))) {
                    memset((((((&raw mut (holb_cfg))) as *mut ipa_ep_cfg_holb)) as *mut core::ffi::c_void), (0 as i32), (16u64));
                    (holb_cfg).en = (((1 as i32)) as u16);
                    (holb_cfg).tmr_val = (((31 as i32)) as u32);
                    result = ipa3_cfg_ep_holb(dl_clnt_hdl, (((((&raw mut (holb_cfg))) as *mut ipa_ep_cfg_holb)) as *const ipa_ep_cfg_holb));
                }
                result = ipa_stop_gsi_channel(dl_clnt_hdl);
                if (result) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d Error stopping DL/DPL channel: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_suspend\0".as_ptr()) as *const u8), (1803 as i32), result) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Error stopping DL/DPL channel: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_suspend\0".as_ptr()) as *const u8), (1803 as i32), result);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Error stopping DL/DPL channel: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_suspend\0".as_ptr()) as *const u8), (1803 as i32), result);
                                }
                            }
                        }
                    }
                    result = ((14 as i32)).wrapping_neg();
                    break '__lbl_unsuspend_dl_and_exit;
                }
                if (!(is_dpl)) {
                    source_pipe_bitmask = ipahal_get_ep_bit(ul_clnt_hdl);
                    source_pipe_reg_idx = ipahal_get_ep_reg_idx(ul_clnt_hdl);
                    result = ipa3_stop_ul_chan_with_data_drain(qmi_req_id, source_pipe_bitmask, source_pipe_reg_idx, should_force_clear, ul_clnt_hdl, ((0 as i32)) != 0);
                    if (result) != 0 {
                        {
                            { {
}
_printk(((b"\x013ipa %s:%d Error stopping UL channel: result = %d\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_suspend\0".as_ptr()) as *const u8), (1817 as i32), result) };
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Error stopping UL channel: result = %d\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_suspend\0".as_ptr()) as *const u8), (1817 as i32), result);
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Error stopping UL channel: result = %d\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_suspend\0".as_ptr()) as *const u8), (1817 as i32), result);
                                    }
                                }
                            }
                        }
                        break '__lbl_start_dl_and_exit;
                    }
                }
                {
                    (log_info__1).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *mut u8) });
                    (log_info__1).line = (1822 as i32);
                    (log_info__1).r#type = (0 as u32);
                    (log_info__1).id_string = (if ((((ipa3_get_client_mapping(((dl_clnt_hdl) as i32))) < ((0 as u32)))) || (((ipa3_get_client_mapping(((dl_clnt_hdl) as i32))) >= ((((134 as i32)) as u32))))) { ((b"Invalid Client\0".as_ptr()) as *const u8) } else { (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((ipa3_get_client_mapping(((dl_clnt_hdl) as i32))) as isize)) });
                    ipa3_dec_client_disable_clks((((&raw mut (log_info__1))) as *mut ipa_active_client_logging_info));
                }
                {
                    (0 as i32);
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_suspend\0".as_ptr()) as *const u8), (1824 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_suspend\0".as_ptr()) as *const u8), (1824 as i32));
                            }
                        }
                    }
                }
                return (0 as i32);
            } // label: start_dl_and_exit
            gsi_start_channel((*(dl_ep)).gsi_chan_hdl);
            if (((((((((((((((*(dl_ep)).client) == ((((19 as i32)) as u32)))) || ((((*(dl_ep)).client) == ((((13 as i32)) as u32)))))) || ((((*(dl_ep)).client) == ((((11 as i32)) as u32)))))) || ((((*(dl_ep)).client) == ((((87 as i32)) as u32)))))) || ((((*(dl_ep)).client) == ((((89 as i32)) as u32)))))) || ((((*(dl_ep)).client) == ((((91 as i32)) as u32)))))) || ((((*(dl_ep)).client) == ((((93 as i32)) as u32))))) {
                res = ipa3_uc_client_add_holb_monitor((((*(dl_ep)).gsi_chan_hdl) as u16), (((3 as i32)) as u32), holb_max_cnt, (0 as u8));
                if (res) != 0 {
                    { {
}
_printk(((b"\x013ipa %s:%d Add HOLB monitor failed for gsi ch %lu\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_suspend\0".as_ptr()) as *const u8), (1835 as i32), (*(dl_ep)).gsi_chan_hdl) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Add HOLB monitor failed for gsi ch %lu\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_suspend\0".as_ptr()) as *const u8), (1835 as i32), (*(dl_ep)).gsi_chan_hdl);
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Add HOLB monitor failed for gsi ch %lu\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_suspend\0".as_ptr()) as *const u8), (1835 as i32), (*(dl_ep)).gsi_chan_hdl);
                            }
                        }
                    }
                }
            }
            ipa3_start_gsi_debug_monitor(dl_clnt_hdl);
            if (((((((*(dl_ep)).client) < ((((134 as i32)) as u32)))) && ((((((*(dl_ep)).client) & ((((1 as i32)) as u32)))) == ((((1 as i32)) as u32)))))) && ((!(is_dpl)))) {
                memset((((((&raw mut (holb_cfg))) as *mut ipa_ep_cfg_holb)) as *mut core::ffi::c_void), (0 as i32), (16u64));
                (holb_cfg).en = (0 as u16);
                (holb_cfg).tmr_val = (0 as u32);
                ipa3_cfg_ep_holb(dl_clnt_hdl, (((((&raw mut (holb_cfg))) as *mut ipa_ep_cfg_holb)) as *const ipa_ep_cfg_holb));
            }
        } // label: unsuspend_dl_and_exit
        if (((*(ipa3_ctx)).ipa_hw_type) < ((((14 as i32)) as u32))) {
            memset((((((&raw mut (ep_cfg_ctrl))) as *mut ipa_ep_cfg_ctrl)) as *mut core::ffi::c_void), (0 as i32), (2u64));
            (ep_cfg_ctrl).ipa_ep_suspend = ((0 as i32)) != 0;
            ipa_cfg_ep_ctrl(dl_clnt_hdl, (((((&raw mut (ep_cfg_ctrl))) as *mut ipa_ep_cfg_ctrl)) as *const ipa_ep_cfg_ctrl));
        }
    } // label: disable_clk_and_exit
    {
        (log_info__2).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *mut u8) });
        (log_info__2).line = (1853 as i32);
        (log_info__2).r#type = (0 as u32);
        (log_info__2).id_string = (if ((((ipa3_get_client_mapping(((dl_clnt_hdl) as i32))) < ((0 as u32)))) || (((ipa3_get_client_mapping(((dl_clnt_hdl) as i32))) >= ((((134 as i32)) as u32))))) { ((b"Invalid Client\0".as_ptr()) as *const u8) } else { (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((ipa3_get_client_mapping(((dl_clnt_hdl) as i32))) as isize)) });
        ipa3_dec_client_disable_clks((((&raw mut (log_info__2))) as *mut ipa_active_client_logging_info));
    }
    return result;
    0 as i32
}

// source line 1858
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_start_gsi_channel(mut clnt_hdl: u32) -> i32 {
    let mut ep: *mut ipa3_ep_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_ep_context);
    let mut result: i32 = 0 as i32;
    let mut gsi_res: u32 = 0 as u32;
    let mut client_type: u32 = 0 as u32;
    let mut res: i32 = 0 as i32;
    let mut holb_max_cnt: u32 = 0 as u32;
    let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut log_info__1: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut log_info__2: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    '__lbl_start_chan_fail: {
        result = ((14 as i32)).wrapping_neg();
        res = (0 as i32);
        holb_max_cnt = (((*(ipa3_ctx)).uc_ctx).holb_monitor).max_cnt_usb;
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d entry\n\0".as_ptr()) as *const u8), ((b"ipa3_start_gsi_channel\0".as_ptr()) as *const u8), (1867 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d entry\n\0".as_ptr()) as *const u8), ((b"ipa3_start_gsi_channel\0".as_ptr()) as *const u8), (1867 as i32));
                    }
                }
            }
        }
        if ((((clnt_hdl) >= ((*(ipa3_ctx)).ipa_num_pipes))) || (((((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((clnt_hdl) as isize))).valid) == ((0 as i32))))) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d Bad parameters.\n\0".as_ptr()) as *const u8), ((b"ipa3_start_gsi_channel\0".as_ptr()) as *const u8), (1870 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Bad parameters.\n\0".as_ptr()) as *const u8), ((b"ipa3_start_gsi_channel\0".as_ptr()) as *const u8), (1870 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Bad parameters.\n\0".as_ptr()) as *const u8), ((b"ipa3_start_gsi_channel\0".as_ptr()) as *const u8), (1870 as i32));
                        }
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        ep = (((((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((clnt_hdl) as isize))) as *mut ipa3_ep_context);
        client_type = ipa3_get_client_mapping(((clnt_hdl) as i32));
        if (!((*(ep)).keep_ipa_awake)) {
            (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *mut u8) });
            (log_info).line = (1877 as i32);
            (log_info).r#type = (0 as u32);
            (log_info).id_string = (if ((((client_type) < ((0 as u32)))) || (((client_type) >= ((((134 as i32)) as u32))))) { ((b"Invalid Client\0".as_ptr()) as *const u8) } else { (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((client_type) as isize)) });
            ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
        }
        gsi_res = ((gsi_start_channel((*(ep)).gsi_chan_hdl)) as u32);
        if ((gsi_res) != ((0 as u32))) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d Error starting channel: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_start_gsi_channel\0".as_ptr()) as *const u8), (1881 as i32), gsi_res) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Error starting channel: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_start_gsi_channel\0".as_ptr()) as *const u8), (1881 as i32), gsi_res);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Error starting channel: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_start_gsi_channel\0".as_ptr()) as *const u8), (1881 as i32), gsi_res);
                        }
                    }
                }
            }
            break '__lbl_start_chan_fail;
        }
        if (((((((((((((((*(ep)).client) == ((((19 as i32)) as u32)))) || ((((*(ep)).client) == ((((13 as i32)) as u32)))))) || ((((*(ep)).client) == ((((11 as i32)) as u32)))))) || ((((*(ep)).client) == ((((87 as i32)) as u32)))))) || ((((*(ep)).client) == ((((89 as i32)) as u32)))))) || ((((*(ep)).client) == ((((91 as i32)) as u32)))))) || ((((*(ep)).client) == ((((93 as i32)) as u32))))) {
            res = ipa3_uc_client_add_holb_monitor((((*(ep)).gsi_chan_hdl) as u16), (((3 as i32)) as u32), holb_max_cnt, (0 as u8));
            if (res) != 0 {
                { {
}
_printk(((b"\x013ipa %s:%d Add HOLB monitor failed for gsi ch %lu\n\0".as_ptr()) as *const u8), ((b"ipa3_start_gsi_channel\0".as_ptr()) as *const u8), (1890 as i32), (*(ep)).gsi_chan_hdl) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Add HOLB monitor failed for gsi ch %lu\n\0".as_ptr()) as *const u8), ((b"ipa3_start_gsi_channel\0".as_ptr()) as *const u8), (1890 as i32), (*(ep)).gsi_chan_hdl);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Add HOLB monitor failed for gsi ch %lu\n\0".as_ptr()) as *const u8), ((b"ipa3_start_gsi_channel\0".as_ptr()) as *const u8), (1890 as i32), (*(ep)).gsi_chan_hdl);
                        }
                    }
                }
            }
        }
        ipa3_start_gsi_debug_monitor(clnt_hdl);
        if (!((*(ep)).keep_ipa_awake)) {
            (log_info__1).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *mut u8) });
            (log_info__1).line = (1895 as i32);
            (log_info__1).r#type = (0 as u32);
            (log_info__1).id_string = (if ((((client_type) < ((0 as u32)))) || (((client_type) >= ((((134 as i32)) as u32))))) { ((b"Invalid Client\0".as_ptr()) as *const u8) } else { (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((client_type) as isize)) });
            ipa3_dec_client_disable_clks((((&raw mut (log_info__1))) as *mut ipa_active_client_logging_info));
        }
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa3_start_gsi_channel\0".as_ptr()) as *const u8), (1897 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa3_start_gsi_channel\0".as_ptr()) as *const u8), (1897 as i32));
                    }
                }
            }
        }
        return (0 as i32);
    } // label: start_chan_fail
    if (!((*(ep)).keep_ipa_awake)) {
        (log_info__2).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *mut u8) });
        (log_info__2).line = (1902 as i32);
        (log_info__2).r#type = (0 as u32);
        (log_info__2).id_string = (if ((((ipa3_get_client_mapping(((clnt_hdl) as i32))) < ((0 as u32)))) || (((ipa3_get_client_mapping(((clnt_hdl) as i32))) >= ((((134 as i32)) as u32))))) { ((b"Invalid Client\0".as_ptr()) as *const u8) } else { (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((ipa3_get_client_mapping(((clnt_hdl) as i32))) as isize)) });
        ipa3_dec_client_disable_clks((((&raw mut (log_info__2))) as *mut ipa_active_client_logging_info));
    }
    return result;
    0 as i32
}

// source line 1907
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_xdci_resume(mut ul_clnt_hdl: u32, mut dl_clnt_hdl: u32, mut is_dpl: bool) -> i32 {
    let mut ul_ep: *mut ipa3_ep_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_ep_context);
    let mut dl_ep: *mut ipa3_ep_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_ep_context);
    let mut gsi_res: u32 = 0 as u32;
    let mut ep_cfg_ctrl: ipa_ep_cfg_ctrl = core::mem::zeroed::<ipa_ep_cfg_ctrl>();
    let mut result: i32 = 0 as i32;
    let mut holb_max_cnt: u32 = (((*(ipa3_ctx)).uc_ctx).holb_monitor).max_cnt_usb;
    let mut holb_cfg: ipa_ep_cfg_holb = core::mem::zeroed::<ipa_ep_cfg_holb>();
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d entry\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_resume\0".as_ptr()) as *const u8), (1919 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d entry\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_resume\0".as_ptr()) as *const u8), (1919 as i32));
                }
            }
        }
    }
    if ((((((dl_clnt_hdl) >= ((*(ipa3_ctx)).ipa_num_pipes))) || (((((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((dl_clnt_hdl) as isize))).valid) == ((0 as i32)))))) || ((((!(is_dpl))) && (((((ul_clnt_hdl) >= ((*(ipa3_ctx)).ipa_num_pipes))) || (((((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ul_clnt_hdl) as isize))).valid) == ((0 as i32))))))))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d Bad parameter.\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_resume\0".as_ptr()) as *const u8), (1924 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Bad parameter.\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_resume\0".as_ptr()) as *const u8), (1924 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Bad parameter.\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_resume\0".as_ptr()) as *const u8), (1924 as i32));
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    dl_ep = (((((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((dl_clnt_hdl) as isize))) as *mut ipa3_ep_context);
    if (!(is_dpl)) {
        ul_ep = (((((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ul_clnt_hdl) as isize))) as *mut ipa3_ep_context);
    }
    {
        let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
        (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *mut u8) });
        (log_info).line = (1931 as i32);
        (log_info).r#type = (0 as u32);
        (log_info).id_string = (if ((((ipa3_get_client_mapping(((dl_clnt_hdl) as i32))) < ((0 as u32)))) || (((ipa3_get_client_mapping(((dl_clnt_hdl) as i32))) >= ((((134 as i32)) as u32))))) { ((b"Invalid Client\0".as_ptr()) as *const u8) } else { (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((ipa3_get_client_mapping(((dl_clnt_hdl) as i32))) as isize)) });
        ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
    }
    if (((*(ipa3_ctx)).ipa_hw_type) < ((((14 as i32)) as u32))) {
        memset((((((&raw mut (ep_cfg_ctrl))) as *mut ipa_ep_cfg_ctrl)) as *mut core::ffi::c_void), (0 as i32), (2u64));
        (ep_cfg_ctrl).ipa_ep_suspend = ((0 as i32)) != 0;
        ipa_cfg_ep_ctrl(dl_clnt_hdl, (((((&raw mut (ep_cfg_ctrl))) as *mut ipa_ep_cfg_ctrl)) as *const ipa_ep_cfg_ctrl));
    }
    gsi_res = ((gsi_start_channel((*(dl_ep)).gsi_chan_hdl)) as u32);
    if ((gsi_res) != ((0 as u32))) {
        { {
}
_printk(((b"\x013ipa %s:%d Error starting DL channel: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_resume\0".as_ptr()) as *const u8), (1943 as i32), gsi_res) };
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Error starting DL channel: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_resume\0".as_ptr()) as *const u8), (1943 as i32), gsi_res);
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Error starting DL channel: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_resume\0".as_ptr()) as *const u8), (1943 as i32), gsi_res);
                }
            }
        }
    }
    if (((((((*(dl_ep)).client) < ((((134 as i32)) as u32)))) && ((((((*(dl_ep)).client) & ((((1 as i32)) as u32)))) == ((((1 as i32)) as u32)))))) && ((!(is_dpl)))) {
        memset((((((&raw mut (holb_cfg))) as *mut ipa_ep_cfg_holb)) as *mut core::ffi::c_void), (0 as i32), (16u64));
        (holb_cfg).en = (0 as u16);
        (holb_cfg).tmr_val = (0 as u32);
        ipa3_cfg_ep_holb(dl_clnt_hdl, (((((&raw mut (holb_cfg))) as *mut ipa_ep_cfg_holb)) as *const ipa_ep_cfg_holb));
    }
    if (!(is_dpl)) {
        result = ipa3_uc_client_add_holb_monitor((((*(dl_ep)).gsi_chan_hdl) as u16), (((3 as i32)) as u32), holb_max_cnt, (0 as u8));
        if (result) != 0 {
            { {
}
_printk(((b"\x013ipa %s:%d Add HOLB monitor failed for gsi ch %lu\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_resume\0".as_ptr()) as *const u8), (1957 as i32), (*(dl_ep)).gsi_chan_hdl) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Add HOLB monitor failed for gsi ch %lu\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_resume\0".as_ptr()) as *const u8), (1957 as i32), (*(dl_ep)).gsi_chan_hdl);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Add HOLB monitor failed for gsi ch %lu\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_resume\0".as_ptr()) as *const u8), (1957 as i32), (*(dl_ep)).gsi_chan_hdl);
                    }
                }
            }
        }
    }
    ipa3_start_gsi_debug_monitor(dl_clnt_hdl);
    if (!(is_dpl)) {
        gsi_res = ((gsi_start_channel((*(ul_ep)).gsi_chan_hdl)) as u32);
        if ((gsi_res) != ((0 as u32))) {
            { {
}
_printk(((b"\x013ipa %s:%d Error starting UL channel: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_resume\0".as_ptr()) as *const u8), (1965 as i32), gsi_res) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Error starting UL channel: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_resume\0".as_ptr()) as *const u8), (1965 as i32), gsi_res);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Error starting UL channel: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_resume\0".as_ptr()) as *const u8), (1965 as i32), gsi_res);
                    }
                }
            }
        }
        ipa3_start_gsi_debug_monitor(ul_clnt_hdl);
    }
    {
        let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
        (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *mut u8) });
        (log_info).line = (1969 as i32);
        (log_info).r#type = (0 as u32);
        (log_info).id_string = (if ((((ipa3_get_client_mapping(((dl_clnt_hdl) as i32))) < ((0 as u32)))) || (((ipa3_get_client_mapping(((dl_clnt_hdl) as i32))) >= ((((134 as i32)) as u32))))) { ((b"Invalid Client\0".as_ptr()) as *const u8) } else { (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((ipa3_get_client_mapping(((dl_clnt_hdl) as i32))) as isize)) });
        ipa3_dec_client_disable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
    }
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_resume\0".as_ptr()) as *const u8), (1971 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa3_xdci_resume\0".as_ptr()) as *const u8), (1971 as i32));
                }
            }
        }
    }
    return (0 as i32);
}

// source line 1990
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_clear_endpoint_delay(mut clnt_hdl: u32) -> i32 {
    let mut ep: *mut ipa3_ep_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_ep_context);
    let mut ep_ctrl: ipa_ep_cfg_ctrl = { let mut __init: ipa_ep_cfg_ctrl = core::mem::zeroed();
__init.ipa_ep_suspend = ((0 as i32)) != 0;
__init };
    let mut req: ipa_enable_force_clear_datapath_req_msg_v01 = { let mut __init: ipa_enable_force_clear_datapath_req_msg_v01 = core::mem::zeroed();
__init.source_pipe_bitmask = (0 as u32);
__init };
    let mut res: i32 = 0 as i32;
    if core::hint::unlikely((!(!(ipa3_ctx).is_null()))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d IPA driver was not initialized\n\0".as_ptr()) as *const u8), ((b"ipa3_clear_endpoint_delay\0".as_ptr()) as *const u8), (1998 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d IPA driver was not initialized\n\0".as_ptr()) as *const u8), ((b"ipa3_clear_endpoint_delay\0".as_ptr()) as *const u8), (1998 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d IPA driver was not initialized\n\0".as_ptr()) as *const u8), ((b"ipa3_clear_endpoint_delay\0".as_ptr()) as *const u8), (1998 as i32));
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if ((((clnt_hdl) >= ((*(ipa3_ctx)).ipa_num_pipes))) || (((((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((clnt_hdl) as isize))).valid) == ((0 as i32))))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d bad parm.\n\0".as_ptr()) as *const u8), ((b"ipa3_clear_endpoint_delay\0".as_ptr()) as *const u8), (2004 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d bad parm.\n\0".as_ptr()) as *const u8), ((b"ipa3_clear_endpoint_delay\0".as_ptr()) as *const u8), (2004 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d bad parm.\n\0".as_ptr()) as *const u8), ((b"ipa3_clear_endpoint_delay\0".as_ptr()) as *const u8), (2004 as i32));
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    ep = (((((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((clnt_hdl) as isize))) as *mut ipa3_ep_context);
    if (!((*(ipa3_ctx)).tethered_flow_control)) {
        let mut source_pipe_bitmask: u32 = ipahal_get_ep_bit(clnt_hdl);
        let mut source_pipe_reg_idx: i32 = ((ipahal_get_ep_reg_idx(clnt_hdl)) as i32);
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d APPS flow control is not enabled\n\0".as_ptr()) as *const u8), ((b"ipa3_clear_endpoint_delay\0".as_ptr()) as *const u8), (2013 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d APPS flow control is not enabled\n\0".as_ptr()) as *const u8), ((b"ipa3_clear_endpoint_delay\0".as_ptr()) as *const u8), (2013 as i32));
                    }
                }
            }
        }
        (req).request_id = clnt_hdl;
        if (((*(ipa3_ctx)).ipa_hw_type) < ((((21 as i32)) as u32))) {
            { let mut __ret_warn_on: i32 = (((!((!((source_pipe_reg_idx) != 0))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipa_client_60();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
            (req).source_pipe_bitmask = source_pipe_bitmask;
        } else {
            (req).source_pipe_bitmask_ext_valid = (((1 as i32)) as u8);
            (*((((&raw mut (req).source_pipe_bitmask_ext)) as *mut u32)).wrapping_offset((source_pipe_reg_idx) as isize)) = source_pipe_bitmask;
        }
        res = ipa3_qmi_enable_force_clear_datapath_send((((&raw mut (req))) as *mut ipa_enable_force_clear_datapath_req_msg_v01));
        if (res) != 0 {
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d enable_force_clear_datapath failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_clear_endpoint_delay\0".as_ptr()) as *const u8), (2027 as i32), res);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d enable_force_clear_datapath failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_clear_endpoint_delay\0".as_ptr()) as *const u8), (2027 as i32), res);
                        }
                    }
                }
            }
        }
        (*(ep)).qmi_request_sent = (((1 as i32)) as u32);
    }
    {
        let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
        (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *mut u8) });
        (log_info).line = (2032 as i32);
        (log_info).r#type = (0 as u32);
        (log_info).id_string = (if ((((ipa3_get_client_mapping(((clnt_hdl) as i32))) < ((0 as u32)))) || (((ipa3_get_client_mapping(((clnt_hdl) as i32))) >= ((((134 as i32)) as u32))))) { ((b"Invalid Client\0".as_ptr()) as *const u8) } else { (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((ipa3_get_client_mapping(((clnt_hdl) as i32))) as isize)) });
        ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
    }
    atomic_set((((&raw mut (*(ep)).disconnect_in_progress)) as *mut atomic_t), (1 as i32));
    (ep_ctrl).ipa_ep_delay = ((0 as i32)) != 0;
    (ep_ctrl).ipa_ep_suspend = ((0 as i32)) != 0;
    ipa_cfg_ep_ctrl(clnt_hdl, (((((&raw mut (ep_ctrl))) as *mut ipa_ep_cfg_ctrl)) as *const ipa_ep_cfg_ctrl));
    {
        let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
        (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *mut u8) });
        (log_info).line = (2043 as i32);
        (log_info).r#type = (0 as u32);
        (log_info).id_string = (if ((((ipa3_get_client_mapping(((clnt_hdl) as i32))) < ((0 as u32)))) || (((ipa3_get_client_mapping(((clnt_hdl) as i32))) >= ((((134 as i32)) as u32))))) { ((b"Invalid Client\0".as_ptr()) as *const u8) } else { (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((ipa3_get_client_mapping(((clnt_hdl) as i32))) as isize)) });
        ipa3_dec_client_disable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
    }
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d client (ep: %d) removed ep delay\n\0".as_ptr()) as *const u8), ((b"ipa3_clear_endpoint_delay\0".as_ptr()) as *const u8), (2045 as i32), clnt_hdl);
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d client (ep: %d) removed ep delay\n\0".as_ptr()) as *const u8), ((b"ipa3_clear_endpoint_delay\0".as_ptr()) as *const u8), (2045 as i32), clnt_hdl);
                }
            }
        }
    }
    return (0 as i32);
}

// source line 2050
unsafe extern "C" fn ipa3_get_gsi_ring_stats(mut ring: *mut IpaHwRingStats_t, mut ctx_stats: *mut ipa3_uc_dbg_stats, mut idx: i32) {
    core::ptr::write_unaligned(((&raw mut (*(ring)).ringFull)) as *mut u32, ioread32((((((((((*(ctx_stats)).uc_dbg_stats_mmio) as *mut u8).wrapping_offset((((idx).wrapping_mul((20 as i32)))) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((0 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void)));
    core::ptr::write_unaligned(((&raw mut (*(ring)).ringEmpty)) as *mut u32, ioread32((((((((((*(ctx_stats)).uc_dbg_stats_mmio) as *mut u8).wrapping_offset((((idx).wrapping_mul((20 as i32)))) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((4 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void)));
    core::ptr::write_unaligned(((&raw mut (*(ring)).ringUsageHigh)) as *mut u32, ioread32((((((((((*(ctx_stats)).uc_dbg_stats_mmio) as *mut u8).wrapping_offset((((idx).wrapping_mul((20 as i32)))) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((8 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void)));
    core::ptr::write_unaligned(((&raw mut (*(ring)).ringUsageLow)) as *mut u32, ioread32((((((((((*(ctx_stats)).uc_dbg_stats_mmio) as *mut u8).wrapping_offset((((idx).wrapping_mul((20 as i32)))) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((12 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void)));
    core::ptr::write_unaligned(((&raw mut (*(ring)).RingUtilCount)) as *mut u32, ioread32((((((((((*(ctx_stats)).uc_dbg_stats_mmio) as *mut u8).wrapping_offset((((idx).wrapping_mul((20 as i32)))) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((16 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void)));
}

// source line 2085
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_get_aqc_gsi_stats(mut stats: *mut ipa_uc_dbg_ring_stats) -> i32 {
    let mut i: i32 = 0 as i32;
    if (!(!((((*(ipa3_ctx)).aqc_ctx).dbg_stats).uc_dbg_stats_mmio).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    {
        let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
        (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *mut u8) });
        (log_info).line = (2092 as i32);
        (log_info).r#type = (((1 as i32)) as u32);
        (log_info).id_string = ((b"ipa3_get_aqc_gsi_stats\0".as_ptr()) as *const u8);
        ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
            ipa3_get_gsi_ring_stats(((((&raw mut ((*(stats)).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset((i) as isize), (((&raw mut ((*(ipa3_ctx)).aqc_ctx).dbg_stats)) as *mut ipa3_uc_dbg_stats), i);
        }
    }
    {
        let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
        (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *mut u8) });
        (log_info).line = (2097 as i32);
        (log_info).r#type = (((1 as i32)) as u32);
        (log_info).id_string = ((b"ipa3_get_aqc_gsi_stats\0".as_ptr()) as *const u8);
        ipa3_dec_client_disable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
    }
    return (0 as i32);
}

// source line 2112
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_get_ntn_gsi_stats(mut stats: *mut ipa_uc_dbg_ring_stats) -> i32 {
    let mut i: i32 = 0 as i32;
    if (!(!((((*(ipa3_ctx)).ntn_ctx).dbg_stats).uc_dbg_stats_mmio).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    {
        let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
        (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *mut u8) });
        (log_info).line = (2119 as i32);
        (log_info).r#type = (((1 as i32)) as u32);
        (log_info).id_string = ((b"ipa3_get_ntn_gsi_stats\0".as_ptr()) as *const u8);
        ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
            ipa3_get_gsi_ring_stats(((((&raw mut ((*(stats)).u).ring)) as *mut IpaHwRingStats_t)).wrapping_offset((i) as isize), (((&raw mut ((*(ipa3_ctx)).ntn_ctx).dbg_stats)) as *mut ipa3_uc_dbg_stats), i);
        }
    }
    {
        let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
        (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *mut u8) });
        (log_info).line = (2124 as i32);
        (log_info).r#type = (((1 as i32)) as u32);
        (log_info).id_string = ((b"ipa3_get_ntn_gsi_stats\0".as_ptr()) as *const u8);
        ipa3_dec_client_disable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
    }
    return (0 as i32);
}

// source line 2139
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_get_rtk_gsi_stats(mut stats: *mut ipa_uc_dbg_ring_stats) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut low: u64 = 0 as u64;
    let mut high: u64 = 0 as u64;
    if (!(!((((*(ipa3_ctx)).rtk_ctx).dbg_stats).uc_dbg_stats_mmio).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    {
        let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
        (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *mut u8) });
        (log_info).line = (2147 as i32);
        (log_info).r#type = (((1 as i32)) as u32);
        (log_info).id_string = ((b"ipa3_get_rtk_gsi_stats\0".as_ptr()) as *const u8);
        ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
            ipa3_get_gsi_ring_stats((((&raw mut ((*((((&raw mut ((*(stats)).u).rtk)) as *mut ipa_uc_dbg_rtk_ring_stats)).wrapping_offset((i) as isize))).commStats)) as *mut IpaHwRingStats_t), (((&raw mut ((*(ipa3_ctx)).rtk_ctx).dbg_stats)) as *mut ipa3_uc_dbg_stats), i);
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut ((*(stats)).u).rtk)) as *mut ipa_uc_dbg_rtk_ring_stats)).wrapping_offset((i) as isize))).trCount)) as *mut u32, ioread32((((((((((((*(ipa3_ctx)).rtk_ctx).dbg_stats).uc_dbg_stats_mmio) as *mut u8).wrapping_offset((((i).wrapping_mul((40 as i32)))) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((20 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void)));
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut ((*(stats)).u).rtk)) as *mut ipa_uc_dbg_rtk_ring_stats)).wrapping_offset((i) as isize))).erCount)) as *mut u32, ioread32((((((((((((*(ipa3_ctx)).rtk_ctx).dbg_stats).uc_dbg_stats_mmio) as *mut u8).wrapping_offset((((i).wrapping_mul((40 as i32)))) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((24 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void)));
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut ((*(stats)).u).rtk)) as *mut ipa_uc_dbg_rtk_ring_stats)).wrapping_offset((i) as isize))).totalAosCount)) as *mut u32, ioread32((((((((((((*(ipa3_ctx)).rtk_ctx).dbg_stats).uc_dbg_stats_mmio) as *mut u8).wrapping_offset((((i).wrapping_mul((40 as i32)))) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((28 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void)));
            low = ((ioread32((((((((((((*(ipa3_ctx)).rtk_ctx).dbg_stats).uc_dbg_stats_mmio) as *mut u8).wrapping_offset((((i).wrapping_mul((40 as i32)))) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((32 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void))) as u64);
            high = ((ioread32(((((((((((((((*(ipa3_ctx)).rtk_ctx).dbg_stats).uc_dbg_stats_mmio) as *mut u8).wrapping_offset((((i).wrapping_mul((40 as i32)))) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((32 as i32)) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((4u64)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void))) as u64);
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut ((*(stats)).u).rtk)) as *mut ipa_uc_dbg_rtk_ring_stats)).wrapping_offset((i) as isize))).busyTime)) as *mut u64, ((low) | (((high) << (((32 as i32)) as u32)))));
        }
    }
    {
        let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
        (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_client.c\0".as_ptr()) as *mut u8) });
        (log_info).line = (2171 as i32);
        (log_info).r#type = (((1 as i32)) as u32);
        (log_info).id_string = ((b"ipa3_get_rtk_gsi_stats\0".as_ptr()) as *const u8);
        ipa3_dec_client_disable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
    }
    return (0 as i32);
}

