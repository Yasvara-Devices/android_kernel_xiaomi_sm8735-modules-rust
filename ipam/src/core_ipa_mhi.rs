// ===========================================================================
// LAYER 1: Module Core Logic — ipa_mhi
// Source: qcom/opensource/dataipa/drivers/platform/msm/ipa/ipa_v3/ipa_mhi.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa3_mhi_stop_gsi_channel: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa3_mhi_stop_gsi_channel ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa3_mhi_reset_channel_internal: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa3_mhi_reset_channel_internal ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa3_mhi_init_engine: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa3_mhi_init_engine ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa3_connect_mhi_pipe: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa3_connect_mhi_pipe ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa3_disconnect_mhi_pipe: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa3_disconnect_mhi_pipe ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa3_mhi_resume_channels_internal: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa3_mhi_resume_channels_internal ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa3_mhi_query_ch_info: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa3_mhi_query_ch_info ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa3_has_open_aggr_frame: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa3_has_open_aggr_frame ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa3_mhi_destroy_channel: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa3_mhi_destroy_channel ; .previous");

// source line 72
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_mhi_stop_gsi_channel(mut client: u32) -> bool {
    let mut res: i32 = 0 as i32;
    let mut ipa_ep_idx: i32 = 0 as i32;
    let mut ep: *mut ipa3_ep_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_ep_context);
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi %s:%d ENTRY\n\0".as_ptr()) as *const u8), ((b"ipa3_mhi_stop_gsi_channel\0".as_ptr()) as *const u8), (78 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi %s:%d ENTRY\n\0".as_ptr()) as *const u8), ((b"ipa3_mhi_stop_gsi_channel\0".as_ptr()) as *const u8), (78 as i32));
            }
        }
    }
    ipa_ep_idx = ipa_get_ep_mapping(client);
    if ((ipa_ep_idx) == (((1 as i32)).wrapping_neg())) {
        {
            { {
}
_printk(((b"\x013ipa_mhi %s:%d Invalid client.\n\0".as_ptr()) as *const u8), ((b"ipa3_mhi_stop_gsi_channel\0".as_ptr()) as *const u8), (81 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi %s:%d Invalid client.\n\0".as_ptr()) as *const u8), ((b"ipa3_mhi_stop_gsi_channel\0".as_ptr()) as *const u8), (81 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi %s:%d Invalid client.\n\0".as_ptr()) as *const u8), ((b"ipa3_mhi_stop_gsi_channel\0".as_ptr()) as *const u8), (81 as i32));
                }
            }
        }
        return (((22 as i32)).wrapping_neg()) != 0;
    }
    ep = (((((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ipa_ep_idx) as isize))) as *mut ipa3_ep_context);
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi %s:%d Stopping GSI channel %ld\n\0".as_ptr()) as *const u8), ((b"ipa3_mhi_stop_gsi_channel\0".as_ptr()) as *const u8), (86 as i32), (*(ep)).gsi_chan_hdl);
            }
        }
    }
    res = gsi_stop_channel((*(ep)).gsi_chan_hdl);
    if ((((((res) != ((0 as i32)))) && (((res) != (((12 as i32)).wrapping_neg()))))) && (((res) != (((11 as i32)).wrapping_neg())))) {
        {
            { {
}
_printk(((b"\x013ipa_mhi %s:%d GSI stop channel failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_mhi_stop_gsi_channel\0".as_ptr()) as *const u8), (92 as i32), res) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi %s:%d GSI stop channel failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_mhi_stop_gsi_channel\0".as_ptr()) as *const u8), (92 as i32), res);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi %s:%d GSI stop channel failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_mhi_stop_gsi_channel\0".as_ptr()) as *const u8), (92 as i32), res);
                }
            }
        }
        { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipa_mhi_87();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
        return ((0 as i32)) != 0;
    }
    if ((res) == ((0 as i32))) {
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi %s:%d GSI channel %ld STOP\n\0".as_ptr()) as *const u8), ((b"ipa3_mhi_stop_gsi_channel\0".as_ptr()) as *const u8), (99 as i32), (*(ep)).gsi_chan_hdl);
                }
            }
        }
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 107
unsafe extern "C" fn ipa3_mhi_reset_gsi_channel(mut client: u32) -> i32 {
    let mut res: i32 = 0 as i32;
    let mut clnt_hdl: i32 = 0 as i32;
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi %s:%d ENTRY\n\0".as_ptr()) as *const u8), ((b"ipa3_mhi_reset_gsi_channel\0".as_ptr()) as *const u8), (112 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi %s:%d ENTRY\n\0".as_ptr()) as *const u8), ((b"ipa3_mhi_reset_gsi_channel\0".as_ptr()) as *const u8), (112 as i32));
            }
        }
    }
    clnt_hdl = ipa_get_ep_mapping(client);
    if ((clnt_hdl) < ((0 as i32))) {
        return ((14 as i32)).wrapping_neg();
    }
    res = ipa3_reset_gsi_channel(((clnt_hdl) as u32));
    if (res) != 0 {
        {
            { {
}
_printk(((b"\x013ipa_mhi %s:%d ipa3_reset_gsi_channel failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_mhi_reset_gsi_channel\0".as_ptr()) as *const u8), (120 as i32), res) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi %s:%d ipa3_reset_gsi_channel failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_mhi_reset_gsi_channel\0".as_ptr()) as *const u8), (120 as i32), res);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi %s:%d ipa3_reset_gsi_channel failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_mhi_reset_gsi_channel\0".as_ptr()) as *const u8), (120 as i32), res);
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi %s:%d EXIT\n\0".as_ptr()) as *const u8), ((b"ipa3_mhi_reset_gsi_channel\0".as_ptr()) as *const u8), (124 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi %s:%d EXIT\n\0".as_ptr()) as *const u8), ((b"ipa3_mhi_reset_gsi_channel\0".as_ptr()) as *const u8), (124 as i32));
            }
        }
    }
    return (0 as i32);
}

// source line 128
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_mhi_reset_channel_internal(mut client: u32) -> i32 {
    let mut res: i32 = 0 as i32;
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi %s:%d ENTRY\n\0".as_ptr()) as *const u8), ((b"ipa3_mhi_reset_channel_internal\0".as_ptr()) as *const u8), (132 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi %s:%d ENTRY\n\0".as_ptr()) as *const u8), ((b"ipa3_mhi_reset_channel_internal\0".as_ptr()) as *const u8), (132 as i32));
            }
        }
    }
    res = ipa3_mhi_reset_gsi_channel(client);
    if (res) != 0 {
        {
            { {
}
_printk(((b"\x013ipa %s:%d ipa3_mhi_reset_gsi_channel failed\n\0".as_ptr()) as *const u8), ((b"ipa3_mhi_reset_channel_internal\0".as_ptr()) as *const u8), (136 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ipa3_mhi_reset_gsi_channel failed\n\0".as_ptr()) as *const u8), ((b"ipa3_mhi_reset_channel_internal\0".as_ptr()) as *const u8), (136 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ipa3_mhi_reset_gsi_channel failed\n\0".as_ptr()) as *const u8), ((b"ipa3_mhi_reset_channel_internal\0".as_ptr()) as *const u8), (136 as i32));
                    }
                }
            }
        }
        ipa_assert();
        return res;
    }
    res = ipa3_disable_data_path(((ipa_get_ep_mapping(client)) as u32));
    if (res) != 0 {
        {
            { {
}
_printk(((b"\x013ipa_mhi %s:%d ipa3_disable_data_path failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_mhi_reset_channel_internal\0".as_ptr()) as *const u8), (143 as i32), res) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi %s:%d ipa3_disable_data_path failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_mhi_reset_channel_internal\0".as_ptr()) as *const u8), (143 as i32), res);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi %s:%d ipa3_disable_data_path failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_mhi_reset_channel_internal\0".as_ptr()) as *const u8), (143 as i32), res);
                }
            }
        }
        return res;
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi %s:%d EXIT\n\0".as_ptr()) as *const u8), ((b"ipa3_mhi_reset_channel_internal\0".as_ptr()) as *const u8), (146 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi %s:%d EXIT\n\0".as_ptr()) as *const u8), ((b"ipa3_mhi_reset_channel_internal\0".as_ptr()) as *const u8), (146 as i32));
            }
        }
    }
    return (0 as i32);
}

// source line 152
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_mhi_start_channel_internal(mut client: u32) -> i32 {
    let mut res: i32 = 0 as i32;
    let mut ipa_ep_idx: i32 = 0 as i32;
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi %s:%d ENTRY\n\0".as_ptr()) as *const u8), ((b"ipa3_mhi_start_channel_internal\0".as_ptr()) as *const u8), (157 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi %s:%d ENTRY\n\0".as_ptr()) as *const u8), ((b"ipa3_mhi_start_channel_internal\0".as_ptr()) as *const u8), (157 as i32));
            }
        }
    }
    ipa_ep_idx = ipa_get_ep_mapping(client);
    if ((ipa_ep_idx) < ((0 as i32))) {
        {
            { {
}
_printk(((b"\x013ipa_mhi %s:%d Invalid client %d\n\0".as_ptr()) as *const u8), ((b"ipa3_mhi_start_channel_internal\0".as_ptr()) as *const u8), (161 as i32), client) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi %s:%d Invalid client %d\n\0".as_ptr()) as *const u8), ((b"ipa3_mhi_start_channel_internal\0".as_ptr()) as *const u8), (161 as i32), client);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi %s:%d Invalid client %d\n\0".as_ptr()) as *const u8), ((b"ipa3_mhi_start_channel_internal\0".as_ptr()) as *const u8), (161 as i32), client);
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    res = ipa3_enable_data_path(((ipa_ep_idx) as u32));
    if (res) != 0 {
        {
            { {
}
_printk(((b"\x013ipa_mhi %s:%d ipa3_enable_data_path failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_mhi_start_channel_internal\0".as_ptr()) as *const u8), (166 as i32), res) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi %s:%d ipa3_enable_data_path failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_mhi_start_channel_internal\0".as_ptr()) as *const u8), (166 as i32), res);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi %s:%d ipa3_enable_data_path failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_mhi_start_channel_internal\0".as_ptr()) as *const u8), (166 as i32), res);
                }
            }
        }
        return res;
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi %s:%d EXIT\n\0".as_ptr()) as *const u8), ((b"ipa3_mhi_start_channel_internal\0".as_ptr()) as *const u8), (169 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi %s:%d EXIT\n\0".as_ptr()) as *const u8), ((b"ipa3_mhi_start_channel_internal\0".as_ptr()) as *const u8), (169 as i32));
            }
        }
    }
    return (0 as i32);
}

// source line 174
unsafe extern "C" fn ipa3_mhi_get_ch_poll_cfg(mut client: u32, mut ch_ctx_host: *mut ipa_mhi_ch_ctx, mut ring_size: i32) -> i32 {
    match ((((ipa_mhi_ch_ctx::__bf_get_pollcfg(((ch_ctx_host) as *const ipa_mhi_ch_ctx))) as i32)) as i128) {
        0 => '__kf_sw_1: {
            if ((((client) < ((((134 as i32)) as u32)))) && (((((client) & ((((1 as i32)) as u32)))) == ((0 as u32))))) {
                return (7 as i32);
            } else {
                if (((*(ipa3_ctx)).ipa_hw_type) >= ((((21 as i32)) as u32))) {
                    return { let __a: i32 = ring_size; let __b: i32 = (2 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
                } else {
                    return { let __a: i32 = { let __a: i32 = ring_size; let __b: i32 = (2 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }; let __b: i32 = (8 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
                }
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            return ((ipa_mhi_ch_ctx::__bf_get_pollcfg(((ch_ctx_host) as *const ipa_mhi_ch_ctx))) as i32);
        },
    }
    0 as i32
}

// source line 194
unsafe extern "C" fn ipa_mhi_start_gsi_channel(mut client: u32, mut ipa_ep_idx: i32, mut params: *mut start_gsi_channel, mut ipa_ep_cfg: *mut ipa_ep_cfg) -> i32 {
    let mut res: i32 = 0 as i32;
    let mut ev_props: gsi_evt_ring_props = core::mem::zeroed::<gsi_evt_ring_props>();
    let mut msi: *mut ipa_mhi_msi_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_mhi_msi_info);
    let mut ch_props: gsi_chan_props = core::mem::zeroed::<gsi_chan_props>();
    let mut ch_scratch: gsi_channel_scratch = core::mem::zeroed::<gsi_channel_scratch>();
    let mut ch_scratch1: gsi_channel_scratch = core::mem::zeroed::<gsi_channel_scratch>();
    let mut ep: *mut ipa3_ep_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_ep_context);
    let mut ep_cfg: *const ipa_gsi_ep_config = (core::ptr::null_mut::<core::ffi::c_void>() as *const ipa_gsi_ep_config);
    let mut ep_cfg_ctrl: ipa_ep_cfg_ctrl = core::mem::zeroed::<ipa_ep_cfg_ctrl>();
    let mut burst_mode_enabled: bool = false;
    let mut code: i32 = 0 as i32;
    let mut __UNIQUE_ID_x__923: i32 = 0 as i32;
    let mut __UNIQUE_ID_y__924: i32 = 0 as i32;
    '__lbl_fail_alloc_evt: {
        '__lbl_fail_alloc_ch: {
            '__lbl_fail_ch_scratch: {
                '__lbl_fail_ch_start: {
                    '__lbl_fail_ep_cfg: {
                        res = (0 as i32);
                        burst_mode_enabled = ((0 as i32)) != 0;
                        code = (0 as i32);
                        {
                            (0 as i32);
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi %s:%d ENTRY\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_start_gsi_channel\0".as_ptr()) as *const u8), (210 as i32));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi %s:%d ENTRY\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_start_gsi_channel\0".as_ptr()) as *const u8), (210 as i32));
                                }
                            }
                        }
                        ep = (((((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ipa_ep_idx) as isize))) as *mut ipa3_ep_context);
                        msi = (*(params)).msi;
                        ep_cfg = ipa_get_gsi_ep_info(client);
                        if (!(!(ep_cfg).is_null())) {
                            {
                                { {
}
_printk(((b"\x013ipa_mhi %s:%d Wrong parameter, ep_cfg is NULL\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_start_gsi_channel\0".as_ptr()) as *const u8), (217 as i32)) };
                                {
                                    if !(ipa3_get_ipc_logbuf()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi %s:%d Wrong parameter, ep_cfg is NULL\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_start_gsi_channel\0".as_ptr()) as *const u8), (217 as i32));
                                    }
                                }
                                {
                                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi %s:%d Wrong parameter, ep_cfg is NULL\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_start_gsi_channel\0".as_ptr()) as *const u8), (217 as i32));
                                    }
                                }
                            }
                            return ((1 as i32)).wrapping_neg();
                        }
                        if (((*(params)).state) == ((((255 as i32)) as u32))) {
                            memset((((((&raw mut (ev_props))) as *mut gsi_evt_ring_props)) as *mut core::ffi::c_void), (0 as i32), (128u64));
                            (ev_props).intf = (0 as u32);
                            (ev_props).intr = (0 as u32);
                            (ev_props).re_size = (((16 as i32)) as u32);
                            (ev_props).ring_len = ((core::ptr::read_unaligned(((&raw mut (*((*(params)).ev_ctx_host)).rlen)) as *const u64)) as u32);
                            (ev_props).ring_base_addr = (if ((((*(params)).assert_bit40) as i32)) != 0 { ((core::ptr::read_unaligned(((&raw mut (*((*(params)).ev_ctx_host)).rbase)) as *const u64)) | ((1099511627776 as u64))) } else { core::ptr::read_unaligned(((&raw mut (*((*(params)).ev_ctx_host)).rbase)) as *const u64) });
                            (ev_props).int_modt = ((((((ipa_mhi_ev_ctx::__bf_get_intmodt((((*(params)).ev_ctx_host) as *const ipa_mhi_ev_ctx))) as i32)).wrapping_mul((32 as i32)))) as u16);
                            (ev_props).int_modc = ((ipa_mhi_ev_ctx::__bf_get_intmodc((((*(params)).ev_ctx_host) as *const ipa_mhi_ev_ctx))) as u8);
                            (ev_props).intvec = (((((*(msi)).data) & ((!((*(msi)).mask))))) | (((core::ptr::read_unaligned(((&raw mut (*((*(params)).ev_ctx_host)).msivec)) as *const u32)) & ((*(msi)).mask))));
                            (ev_props).msi_addr = (if ((((*(params)).assert_bit40) as i32)) != 0 { (((((((((*(msi)).addr_hi) as u64)) << (((32 as i32)) as u32))) | ((((*(msi)).addr_low) as u64)))) | ((1099511627776 as u64))) } else { (((((((*(msi)).addr_hi) as u64)) << (((32 as i32)) as u32))) | ((((*(msi)).addr_low) as u64))) });
                            (ev_props).rp_update_addr = (if ((((*(params)).assert_bit40) as i32)) != 0 { (((((*(params)).event_context_addr).wrapping_add((28 as u64)))) | ((1099511627776 as u64))) } else { (((*(params)).event_context_addr).wrapping_add((28 as u64))) });
                            (ev_props).exclusive = ((1 as i32)) != 0;
                            (ev_props).err_cb = (*(params)).ev_err_cb;
                            (ev_props).user_data = (*(params)).channel;
                            (ev_props).evchid_valid = ((1 as i32)) != 0;
                            (ev_props).evchid = (*(params)).evchid;
                            {
                                (0 as i32);
                                {
                                    if !(ipa3_get_ipc_logbuf()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi %s:%d allocating event ring ep:%u evchid:%u\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_start_gsi_channel\0".as_ptr()) as *const u8), (246 as i32), ipa_ep_idx, (((ev_props).evchid) as i32));
                                    }
                                }
                                {
                                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi %s:%d allocating event ring ep:%u evchid:%u\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_start_gsi_channel\0".as_ptr()) as *const u8), (246 as i32), ipa_ep_idx, (((ev_props).evchid) as i32));
                                    }
                                }
                            }
                            res = gsi_alloc_evt_ring((((&raw mut (ev_props))) as *mut gsi_evt_ring_props), (*(ipa3_ctx)).gsi_dev_hdl, (((&raw mut (*(ep)).gsi_evt_ring_hdl)) as *mut u64));
                            if (res) != 0 {
                                {
                                    { {
}
_printk(((b"\x013ipa_mhi %s:%d gsi_alloc_evt_ring failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_start_gsi_channel\0".as_ptr()) as *const u8), (250 as i32), res) };
                                    {
                                        if !(ipa3_get_ipc_logbuf()).is_null() {
                                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi %s:%d gsi_alloc_evt_ring failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_start_gsi_channel\0".as_ptr()) as *const u8), (250 as i32), res);
                                        }
                                    }
                                    {
                                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi %s:%d gsi_alloc_evt_ring failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_start_gsi_channel\0".as_ptr()) as *const u8), (250 as i32), res);
                                        }
                                    }
                                }
                                break '__lbl_fail_alloc_evt;
                            }
                            {
                                (0 as i32);
                                {
                                    if !(ipa3_get_ipc_logbuf()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi %s:%d client %d, caching event ring hdl %lu\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_start_gsi_channel\0".as_ptr()) as *const u8), (255 as i32), client, (*(ep)).gsi_evt_ring_hdl);
                                    }
                                }
                                {
                                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi %s:%d client %d, caching event ring hdl %lu\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_start_gsi_channel\0".as_ptr()) as *const u8), (255 as i32), client, (*(ep)).gsi_evt_ring_hdl);
                                    }
                                }
                            }
                            (*((*(params)).cached_gsi_evt_ring_hdl)) = (*(ep)).gsi_evt_ring_hdl;
                        } else {
                            {
                                (0 as i32);
                                {
                                    if !(ipa3_get_ipc_logbuf()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi %s:%d event ring already exists: evt_ring_hdl=%lu\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_start_gsi_channel\0".as_ptr()) as *const u8), (261 as i32), (*((*(params)).cached_gsi_evt_ring_hdl)));
                                    }
                                }
                                {
                                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi %s:%d event ring already exists: evt_ring_hdl=%lu\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_start_gsi_channel\0".as_ptr()) as *const u8), (261 as i32), (*((*(params)).cached_gsi_evt_ring_hdl)));
                                    }
                                }
                            }
                            (*(ep)).gsi_evt_ring_hdl = (*((*(params)).cached_gsi_evt_ring_hdl));
                        }
                        {
                            (0 as i32);
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi %s:%d Ring event db: evt_ring_hdl=%lu host_wp=0x%llx\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_start_gsi_channel\0".as_ptr()) as *const u8), (273 as i32), (*(ep)).gsi_evt_ring_hdl, core::ptr::read_unaligned(((&raw mut (*((*(params)).ev_ctx_host)).wp)) as *const u64));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi %s:%d Ring event db: evt_ring_hdl=%lu host_wp=0x%llx\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_start_gsi_channel\0".as_ptr()) as *const u8), (273 as i32), (*(ep)).gsi_evt_ring_hdl, core::ptr::read_unaligned(((&raw mut (*((*(params)).ev_ctx_host)).wp)) as *const u64));
                                }
                            }
                        }
                        res = gsi_ring_evt_ring_db((*(ep)).gsi_evt_ring_hdl, core::ptr::read_unaligned(((&raw mut (*((*(params)).ev_ctx_host)).wp)) as *const u64));
                        if (res) != 0 {
                            {
                                { {
}
_printk(((b"\x013ipa_mhi %s:%d fail to ring evt ring db %d. hdl=%lu wp=0x%llx\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_start_gsi_channel\0".as_ptr()) as *const u8), (278 as i32), res, (*(ep)).gsi_evt_ring_hdl, core::ptr::read_unaligned(((&raw mut (*((*(params)).ev_ctx_host)).wp)) as *const u64)) };
                                {
                                    if !(ipa3_get_ipc_logbuf()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi %s:%d fail to ring evt ring db %d. hdl=%lu wp=0x%llx\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_start_gsi_channel\0".as_ptr()) as *const u8), (278 as i32), res, (*(ep)).gsi_evt_ring_hdl, core::ptr::read_unaligned(((&raw mut (*((*(params)).ev_ctx_host)).wp)) as *const u64));
                                    }
                                }
                                {
                                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi %s:%d fail to ring evt ring db %d. hdl=%lu wp=0x%llx\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_start_gsi_channel\0".as_ptr()) as *const u8), (278 as i32), res, (*(ep)).gsi_evt_ring_hdl, core::ptr::read_unaligned(((&raw mut (*((*(params)).ev_ctx_host)).wp)) as *const u64));
                                    }
                                }
                            }
                            break '__lbl_fail_alloc_ch;
                        }
                        memset((((((&raw mut (ch_props))) as *mut gsi_chan_props)) as *mut core::ffi::c_void), (0 as i32), (120u64));
                        (ch_props).prot = (0 as u32);
                        (ch_props).dir = (((if ((((client) < ((((134 as i32)) as u32)))) && (((((client) & ((((1 as i32)) as u32)))) == ((0 as u32))))) { (1 as i32) } else { (0 as i32) })) as u32);
                        (ch_props).ch_id = (((*(ep_cfg)).ipa_gsi_chan_num) as u8);
                        (ch_props).evt_ring_hdl = (*((*(params)).cached_gsi_evt_ring_hdl));
                        (ch_props).re_size = (((16 as i32)) as u32);
                        (ch_props).ring_len = ((core::ptr::read_unaligned(((&raw mut (*((*(params)).ch_ctx_host)).rlen)) as *const u64)) as u32);
                        (ch_props).ring_base_addr = (if ((((*(params)).assert_bit40) as i32)) != 0 { ((core::ptr::read_unaligned(((&raw mut (*((*(params)).ch_ctx_host)).rbase)) as *const u64)) | ((1099511627776 as u64))) } else { core::ptr::read_unaligned(((&raw mut (*((*(params)).ch_ctx_host)).rbase)) as *const u64) });
                        if ((((client) != ((((81 as i32)) as u32)))) && (((((((ipa_mhi_ch_ctx::__bf_get_brstmode((((*(params)).ch_ctx_host) as *const ipa_mhi_ch_ctx))) as i32)) == ((0 as i32)))) || (((((ipa_mhi_ch_ctx::__bf_get_brstmode((((*(params)).ch_ctx_host) as *const ipa_mhi_ch_ctx))) as i32)) == ((3 as i32))))))) {
                            burst_mode_enabled = ((1 as i32)) != 0;
                        }
                        if (((((*(ipa3_ctx)).ipa_hw_type) >= ((((14 as i32)) as u32)))) && ((!(burst_mode_enabled)))) {
                            (ch_props).use_db_eng = (0 as u32);
                        } else {
                            (ch_props).use_db_eng = (((1 as i32)) as u32);
                        }
                        (ch_props).db_in_bytes = (((1 as i32)) as u8);
                        (ch_props).low_latency_en = (0 as u8);
                        (ch_props).max_prefetch = (0 as u32);
                        (ch_props).low_weight = (((1 as i32)) as u8);
                        (ch_props).prefetch_mode = (*(ep_cfg)).prefetch_mode;
                        (ch_props).empty_lvl_threshold = (*(ep_cfg)).prefetch_threshold;
                        (ch_props).err_cb = (*(params)).ch_err_cb;
                        (ch_props).chan_user_data = (*(params)).channel;
                        res = gsi_alloc_channel((((&raw mut (ch_props))) as *mut gsi_chan_props), (*(ipa3_ctx)).gsi_dev_hdl, (((&raw mut (*(ep)).gsi_chan_hdl)) as *mut u64));
                        if (res) != 0 {
                            {
                                { {
}
_printk(((b"\x013ipa_mhi %s:%d gsi_alloc_channel failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_start_gsi_channel\0".as_ptr()) as *const u8), (318 as i32), res) };
                                {
                                    if !(ipa3_get_ipc_logbuf()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi %s:%d gsi_alloc_channel failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_start_gsi_channel\0".as_ptr()) as *const u8), (318 as i32), res);
                                    }
                                }
                                {
                                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi %s:%d gsi_alloc_channel failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_start_gsi_channel\0".as_ptr()) as *const u8), (318 as i32), res);
                                    }
                                }
                            }
                            break '__lbl_fail_alloc_ch;
                        }
                        memset((((((&raw mut (ch_scratch))) as *mut gsi_channel_scratch)) as *mut core::ffi::c_void), (0 as i32), (24u64));
                        core::ptr::write_unaligned(((&raw mut (*(((&raw mut (ch_scratch).mhi)) as *mut gsi_mhi_channel_scratch)).mhi_host_wp_addr)) as *mut u64, (if ((((*(params)).assert_bit40) as i32)) != 0 { (((((*(params)).channel_context_addr).wrapping_add((36 as u64)))) | ((1099511627776 as u64))) } else { (((*(params)).channel_context_addr).wrapping_add((36 as u64))) }));
                        gsi_mhi_channel_scratch::__bf_set_assert_bit40((((&raw mut (ch_scratch).mhi)) as *mut gsi_mhi_channel_scratch), (((*(params)).assert_bit40) as u32));
                        if (((*(ipa3_ctx)).ipa_hw_type) < ((((14 as i32)) as u32))) {
                            gsi_mhi_channel_scratch::__bf_set_max_outstanding_tre((((&raw mut (ch_scratch).mhi)) as *mut gsi_mhi_channel_scratch), (((((*(ep_cfg)).ipa_if_tlv) as u32)).wrapping_mul((ch_props).re_size)));
                            gsi_mhi_channel_scratch::__bf_set_outstanding_threshold((((&raw mut (ch_scratch).mhi)) as *mut gsi_mhi_channel_scratch), (((({ let mut __UNIQUE_ID_x__923: i32 = { let __a: i32 = (*(ep_cfg)).ipa_if_tlv; let __b: i32 = (2 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
let mut __UNIQUE_ID_y__924: i32 = (8 as i32);
{
    {
    }
}
(if ((__UNIQUE_ID_x__923) < (__UNIQUE_ID_y__924)) { __UNIQUE_ID_x__923 } else { __UNIQUE_ID_y__924 }) }) as u32)).wrapping_mul((ch_props).re_size)));
                        }
                        gsi_mhi_channel_scratch::__bf_set_oob_mod_threshold((((&raw mut (ch_scratch).mhi)) as *mut gsi_mhi_channel_scratch), (((4 as i32)) as u32));
                        if burst_mode_enabled {
                            gsi_mhi_channel_scratch::__bf_set_burst_mode_enabled((((&raw mut (ch_scratch).mhi)) as *mut gsi_mhi_channel_scratch), ((burst_mode_enabled) as u32));
                            gsi_mhi_channel_scratch::__bf_set_polling_configuration((((&raw mut (ch_scratch).mhi)) as *mut gsi_mhi_channel_scratch), ((ipa3_mhi_get_ch_poll_cfg(client, (*(params)).ch_ctx_host, (({ let __a: u32 = (ch_props).ring_len; let __b: u32 = (ch_props).re_size; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as i32))) as u32));
                            gsi_mhi_channel_scratch::__bf_set_polling_mode((((&raw mut (ch_scratch).mhi)) as *mut gsi_mhi_channel_scratch), (0 as u32));
                        } else {
                            gsi_mhi_channel_scratch::__bf_set_burst_mode_enabled((((&raw mut (ch_scratch).mhi)) as *mut gsi_mhi_channel_scratch), (0 as u32));
                        }
                        if (((((*(ipa3_ctx)).ipa_hw_type) >= ((((17 as i32)) as u32)))) && ((((*(ipa3_ctx)).platform_type) == ((0 as u32))))) {
                            memset((((((&raw mut (ch_scratch1))) as *mut gsi_channel_scratch)) as *mut core::ffi::c_void), (0 as i32), (24u64));
                            core::ptr::write_unaligned(((&raw mut (*(((&raw mut (ch_scratch1).mhi_v2)) as *mut gsi_mhi_channel_scratch_v2)).mhi_host_wp_addr_lo)) as *mut u32, ((((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (ch_scratch).mhi)) as *mut gsi_mhi_channel_scratch)).mhi_host_wp_addr)) as *const u64)) & ((((4294967295 as u32)) as u64)))) as u32));
                            gsi_mhi_channel_scratch_v2::__bf_set_mhi_host_wp_addr_hi((((&raw mut (ch_scratch1).mhi_v2)) as *mut gsi_mhi_channel_scratch_v2), ((((((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (ch_scratch).mhi)) as *mut gsi_mhi_channel_scratch)).mhi_host_wp_addr)) as *const u64)) & ((((2194728288256 as i64)) as u64)))) >> (((32 as i32)) as u32))) as u32));
                            if (((((*(ipa3_ctx)).ipa_hw_type) >= ((((21 as i32)) as u32)))) && (((client) == ((((43 as i32)) as u32))))) {
                                gsi_update_almst_empty_thrshold((*(ep)).gsi_chan_hdl, ((gsi_mhi_channel_scratch::__bf_get_polling_configuration((((&raw mut (ch_scratch).mhi)) as *const gsi_mhi_channel_scratch))) as u16));
                            } else {
                                gsi_mhi_channel_scratch_v2::__bf_set_polling_configuration((((&raw mut (ch_scratch1).mhi_v2)) as *mut gsi_mhi_channel_scratch_v2), gsi_mhi_channel_scratch::__bf_get_polling_configuration((((&raw mut (ch_scratch).mhi)) as *const gsi_mhi_channel_scratch)));
                            }
                            gsi_mhi_channel_scratch_v2::__bf_set_assert_bit40((((&raw mut (ch_scratch1).mhi_v2)) as *mut gsi_mhi_channel_scratch_v2), gsi_mhi_channel_scratch::__bf_get_assert_bit40((((&raw mut (ch_scratch).mhi)) as *const gsi_mhi_channel_scratch)));
                            gsi_mhi_channel_scratch_v2::__bf_set_burst_mode_enabled((((&raw mut (ch_scratch1).mhi_v2)) as *mut gsi_mhi_channel_scratch_v2), gsi_mhi_channel_scratch::__bf_get_burst_mode_enabled((((&raw mut (ch_scratch).mhi)) as *const gsi_mhi_channel_scratch)));
                            gsi_mhi_channel_scratch_v2::__bf_set_polling_mode((((&raw mut (ch_scratch1).mhi_v2)) as *mut gsi_mhi_channel_scratch_v2), gsi_mhi_channel_scratch::__bf_get_polling_mode((((&raw mut (ch_scratch).mhi)) as *const gsi_mhi_channel_scratch)));
                            gsi_mhi_channel_scratch_v2::__bf_set_oob_mod_threshold((((&raw mut (ch_scratch1).mhi_v2)) as *mut gsi_mhi_channel_scratch_v2), gsi_mhi_channel_scratch::__bf_get_oob_mod_threshold((((&raw mut (ch_scratch).mhi)) as *const gsi_mhi_channel_scratch)));
                            res = gsi_write_channel_scratch((*(ep)).gsi_chan_hdl, ch_scratch1);
                        } else {
                            res = gsi_write_channel_scratch((*(ep)).gsi_chan_hdl, ch_scratch);
                        }
                        if (res) != 0 {
                            {
                                { {
}
_printk(((b"\x013ipa_mhi %s:%d gsi_write_channel_scratch failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_start_gsi_channel\0".as_ptr()) as *const u8), (379 as i32), res) };
                                {
                                    if !(ipa3_get_ipc_logbuf()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi %s:%d gsi_write_channel_scratch failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_start_gsi_channel\0".as_ptr()) as *const u8), (379 as i32), res);
                                    }
                                }
                                {
                                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi %s:%d gsi_write_channel_scratch failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_start_gsi_channel\0".as_ptr()) as *const u8), (379 as i32), res);
                                    }
                                }
                            }
                            break '__lbl_fail_ch_scratch;
                        }
                        (*((*(params)).mhi)) = core::ptr::read_unaligned(((&raw mut (ch_scratch).mhi)) as *const gsi_mhi_channel_scratch);
                        res = ipa3_enable_data_path(((ipa_ep_idx) as u32));
                        if (res) != 0 {
                            {
                                { {
}
_printk(((b"\x013ipa_mhi %s:%d enable data path failed res=%d clnt=%d.\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_start_gsi_channel\0".as_ptr()) as *const u8), (388 as i32), res, ipa_ep_idx) };
                                {
                                    if !(ipa3_get_ipc_logbuf()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi %s:%d enable data path failed res=%d clnt=%d.\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_start_gsi_channel\0".as_ptr()) as *const u8), (388 as i32), res, ipa_ep_idx);
                                    }
                                }
                                {
                                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi %s:%d enable data path failed res=%d clnt=%d.\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_start_gsi_channel\0".as_ptr()) as *const u8), (388 as i32), res, ipa_ep_idx);
                                    }
                                }
                            }
                            break '__lbl_fail_ep_cfg;
                        }
                        if (!((*(ep)).skip_ep_cfg)) {
                            if (ipa3_cfg_ep(((ipa_ep_idx) as u32), ((ipa_ep_cfg) as *const ipa_ep_cfg))) != 0 {
                                {
                                    { {
}
_printk(((b"\x013ipa %s:%d fail to configure EP.\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_start_gsi_channel\0".as_ptr()) as *const u8), (394 as i32)) };
                                    if !(ipa3_ctx).is_null() {
                                        {
                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to configure EP.\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_start_gsi_channel\0".as_ptr()) as *const u8), (394 as i32));
                                            }
                                        }
                                        {
                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to configure EP.\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_start_gsi_channel\0".as_ptr()) as *const u8), (394 as i32));
                                            }
                                        }
                                    }
                                }
                                break '__lbl_fail_ep_cfg;
                            }
                            if (ipa3_cfg_ep_status(((ipa_ep_idx) as u32), (((((&raw mut (*(ep)).status)) as *mut ipahal_reg_ep_cfg_status)) as *const ipahal_reg_ep_cfg_status))) != 0 {
                                {
                                    { {
}
_printk(((b"\x013ipa %s:%d fail to configure status of EP.\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_start_gsi_channel\0".as_ptr()) as *const u8), (398 as i32)) };
                                    if !(ipa3_ctx).is_null() {
                                        {
                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to configure status of EP.\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_start_gsi_channel\0".as_ptr()) as *const u8), (398 as i32));
                                            }
                                        }
                                        {
                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to configure status of EP.\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_start_gsi_channel\0".as_ptr()) as *const u8), (398 as i32));
                                            }
                                        }
                                    }
                                }
                                break '__lbl_fail_ep_cfg;
                            }
                            {
                                (0 as i32);
                                {
                                    if !(ipa3_get_ipc_logbuf()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi %s:%d ep configuration successful\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_start_gsi_channel\0".as_ptr()) as *const u8), (401 as i32));
                                    }
                                }
                                {
                                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi %s:%d ep configuration successful\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_start_gsi_channel\0".as_ptr()) as *const u8), (401 as i32));
                                    }
                                }
                            }
                        } else {
                            {
                                (0 as i32);
                                {
                                    if !(ipa3_get_ipc_logbuf()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi %s:%d skipping ep configuration\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_start_gsi_channel\0".as_ptr()) as *const u8), (403 as i32));
                                    }
                                }
                                {
                                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi %s:%d skipping ep configuration\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_start_gsi_channel\0".as_ptr()) as *const u8), (403 as i32));
                                    }
                                }
                            }
                            if ((((((((((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ipa_ep_idx) as isize))).client) < ((((134 as i32)) as u32)))) && (((((((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ipa_ep_idx) as isize))).client) & ((((1 as i32)) as u32)))) == ((0 as u32)))))) && (((((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ipa_ep_idx) as isize))).client) == ((((42 as i32)) as u32)))))) && ((!((ipa3_is_mhip_offload_enabled()) != 0)))) {
                                if (ipa3_cfg_ep_seq(((ipa_ep_idx) as u32), (((((&raw mut (*(ipa_ep_cfg)).seq)) as *mut ipa_ep_cfg_seq)) as *const ipa_ep_cfg_seq))) != 0 {
                                    {
                                        { {
}
_printk(((b"\x013ipa_mhi %s:%d fail to configure USB pipe seq\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_start_gsi_channel\0".as_ptr()) as *const u8), (409 as i32)) };
                                        {
                                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi %s:%d fail to configure USB pipe seq\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_start_gsi_channel\0".as_ptr()) as *const u8), (409 as i32));
                                            }
                                        }
                                        {
                                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi %s:%d fail to configure USB pipe seq\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_start_gsi_channel\0".as_ptr()) as *const u8), (409 as i32));
                                            }
                                        }
                                    }
                                    break '__lbl_fail_ep_cfg;
                                }
                            }
                        }
                        if (((((((*(ep)).client) < ((((134 as i32)) as u32)))) && ((((((*(ep)).client) & ((((1 as i32)) as u32)))) == ((0 as u32)))))) && (((((*(ep)).skip_ep_cfg) as i32)) != 0)) {
                            memset((((((&raw mut (ep_cfg_ctrl))) as *mut ipa_ep_cfg_ctrl)) as *mut core::ffi::c_void), (0 as i32), (2u64));
                            (ep_cfg_ctrl).ipa_ep_delay = ((1 as i32)) != 0;
                            (*(ep)).ep_delay_set = ((1 as i32)) != 0;
                            res = ipa_cfg_ep_ctrl(((ipa_ep_idx) as u32), (((((&raw mut (ep_cfg_ctrl))) as *mut ipa_ep_cfg_ctrl)) as *const ipa_ep_cfg_ctrl));
                            if (res) != 0 {
                                { {
}
_printk(((b"\x013ipa_mhi %s:%d client (ep: %d) failed result=%d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_start_gsi_channel\0".as_ptr()) as *const u8), (423 as i32), ipa_ep_idx, res) };
                                {
                                    if !(ipa3_get_ipc_logbuf()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi %s:%d client (ep: %d) failed result=%d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_start_gsi_channel\0".as_ptr()) as *const u8), (423 as i32), ipa_ep_idx, res);
                                    }
                                }
                                {
                                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi %s:%d client (ep: %d) failed result=%d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_start_gsi_channel\0".as_ptr()) as *const u8), (423 as i32), ipa_ep_idx, res);
                                    }
                                }
                            } else {
                                (0 as i32);
                                {
                                    if !(ipa3_get_ipc_logbuf()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi %s:%d client (ep: %d) success\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_start_gsi_channel\0".as_ptr()) as *const u8), (425 as i32), ipa_ep_idx);
                                    }
                                }
                                {
                                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi %s:%d client (ep: %d) success\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_start_gsi_channel\0".as_ptr()) as *const u8), (425 as i32), ipa_ep_idx);
                                    }
                                }
                            }
                        } else {
                            (*(ep)).ep_delay_set = ((0 as i32)) != 0;
                        }
                        if (((!((*(ep)).skip_ep_cfg))) && (((((client) < ((((134 as i32)) as u32)))) && (((((client) & ((((1 as i32)) as u32)))) == ((0 as u32))))))) {
                            ipa3_install_dflt_flt_rules(((ipa_ep_idx) as u32));
                        }
                        {
                            (0 as i32);
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi %s:%d Starting channel\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_start_gsi_channel\0".as_ptr()) as *const u8), (433 as i32));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi %s:%d Starting channel\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_start_gsi_channel\0".as_ptr()) as *const u8), (433 as i32));
                                }
                            }
                        }
                        res = gsi_start_channel((*(ep)).gsi_chan_hdl);
                        if (res) != 0 {
                            {
                                { {
}
_printk(((b"\x013ipa_mhi %s:%d gsi_start_channel failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_start_gsi_channel\0".as_ptr()) as *const u8), (436 as i32), res) };
                                {
                                    if !(ipa3_get_ipc_logbuf()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi %s:%d gsi_start_channel failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_start_gsi_channel\0".as_ptr()) as *const u8), (436 as i32), res);
                                    }
                                }
                                {
                                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi %s:%d gsi_start_channel failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_start_gsi_channel\0".as_ptr()) as *const u8), (436 as i32), res);
                                    }
                                }
                            }
                            break '__lbl_fail_ch_start;
                        }
                        if (((((((((((((*(ep)).client) < ((((134 as i32)) as u32)))) && ((((((*(ep)).client) & ((((1 as i32)) as u32)))) == ((0 as u32)))))) && (((((*(ep)).skip_ep_cfg) as i32)) != 0))) && (((((*(ipa3_ctx)).ipa_endp_delay_wa) as i32)) != 0))) && ((!((ipa3_is_mhip_offload_enabled()) != 0))))) && ((!((((((((*(ep)).client) == ((((110 as i32)) as u32)))) || ((((*(ep)).client) == ((((111 as i32)) as u32)))))) && ((((ipa3_is_modem_up()) as i32)) != 0)))))) {
                            res = gsi_enable_flow_control_ee((((*(ep)).gsi_chan_hdl) as u32), (0 as u32), (((&raw mut (code))) as *mut i32));
                            if ((res) == ((0 as i32))) {
                                {
                                    (0 as i32);
                                    {
                                        if !(ipa3_get_ipc_logbuf()).is_null() {
                                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi %s:%d flow ctrl sussess gsi ch %lu code %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_start_gsi_channel\0".as_ptr()) as *const u8), (448 as i32), (*(ep)).gsi_chan_hdl, code);
                                        }
                                    }
                                    {
                                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi %s:%d flow ctrl sussess gsi ch %lu code %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_start_gsi_channel\0".as_ptr()) as *const u8), (448 as i32), (*(ep)).gsi_chan_hdl, code);
                                        }
                                    }
                                }
                            } else {
                                {
                                    (0 as i32);
                                    {
                                        if !(ipa3_get_ipc_logbuf()).is_null() {
                                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi %s:%d failed to flow ctrll gsi ch %lu code %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_start_gsi_channel\0".as_ptr()) as *const u8), (451 as i32), (*(ep)).gsi_chan_hdl, code);
                                        }
                                    }
                                    {
                                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi %s:%d failed to flow ctrll gsi ch %lu code %d\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_start_gsi_channel\0".as_ptr()) as *const u8), (451 as i32), (*(ep)).gsi_chan_hdl, code);
                                        }
                                    }
                                }
                            }
                        }
                        {
                            (0 as i32);
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi %s:%d EXIT\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_start_gsi_channel\0".as_ptr()) as *const u8), (455 as i32));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi %s:%d EXIT\n\0".as_ptr()) as *const u8), ((b"ipa_mhi_start_gsi_channel\0".as_ptr()) as *const u8), (455 as i32));
                                }
                            }
                        }
                        return (0 as i32);
                    } // label: fail_ep_cfg
                    ipa3_disable_data_path(((ipa_ep_idx) as u32));
                } // label: fail_ch_start
            } // label: fail_ch_scratch
            gsi_dealloc_channel((*(ep)).gsi_chan_hdl);
        } // label: fail_alloc_ch
        gsi_dealloc_evt_ring((*(ep)).gsi_evt_ring_hdl);
        (*(ep)).gsi_evt_ring_hdl = (((!((0 as i32)))) as u64);
    } // label: fail_alloc_evt
    return res;
    0 as i32
}

// source line 470
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_mhi_init_engine(mut params: *mut ipa_mhi_init_engine) -> i32 {
    let mut res: i32 = 0 as i32;
    let mut gsi_scratch: gsi_device_scratch = core::mem::zeroed::<gsi_device_scratch>();
    let mut gsi_ep_info: *const ipa_gsi_ep_config = (core::ptr::null_mut::<core::ffi::c_void>() as *const ipa_gsi_ep_config);
    let mut ipa_mhi_max_ul_channels: u32 = 0 as u32;
    let mut ipa_mhi_max_dl_channels: u32 = 0 as u32;
    '__lbl_fail_init_engine: {
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi %s:%d ENTRY\n\0".as_ptr()) as *const u8), ((b"ipa3_mhi_init_engine\0".as_ptr()) as *const u8), (477 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi %s:%d ENTRY\n\0".as_ptr()) as *const u8), ((b"ipa3_mhi_init_engine\0".as_ptr()) as *const u8), (477 as i32));
                }
            }
        }
        if (!(!(params).is_null())) {
            {
                { {
}
_printk(((b"\x013ipa_mhi %s:%d null args\n\0".as_ptr()) as *const u8), ((b"ipa3_mhi_init_engine\0".as_ptr()) as *const u8), (480 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi %s:%d null args\n\0".as_ptr()) as *const u8), ((b"ipa3_mhi_init_engine\0".as_ptr()) as *const u8), (480 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi %s:%d null args\n\0".as_ptr()) as *const u8), ((b"ipa3_mhi_init_engine\0".as_ptr()) as *const u8), (480 as i32));
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        ipa_mhi_max_ul_channels = (((2 as i32)) as u32);
        ipa_mhi_max_dl_channels = (((3 as i32)) as u32);
        if (((((*(ipa3_ctx)).ipa_config_is_auto) as i32)) == ((1 as i32))) {
            { let __old = ipa_mhi_max_ul_channels; let __nv = (__old).wrapping_add(1); ipa_mhi_max_ul_channels = __nv; __old };
            { let __old = ipa_mhi_max_dl_channels; let __nv = (__old).wrapping_add(1); ipa_mhi_max_dl_channels = __nv; __old };
        }
        if ((((ipa_mhi_max_ul_channels).wrapping_add(ipa_mhi_max_dl_channels))) > ((((((*((((&raw mut (*(ipa3_ctx)).mhi_evid_limits)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))).wrapping_sub((*((((&raw mut (*(ipa3_ctx)).mhi_evid_limits)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))))).wrapping_add((((1 as i32)) as u32))))) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d Not enough event rings for MHI\n\0".as_ptr()) as *const u8), ((b"ipa3_mhi_init_engine\0".as_ptr()) as *const u8), (496 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Not enough event rings for MHI\n\0".as_ptr()) as *const u8), ((b"ipa3_mhi_init_engine\0".as_ptr()) as *const u8), (496 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Not enough event rings for MHI\n\0".as_ptr()) as *const u8), ((b"ipa3_mhi_init_engine\0".as_ptr()) as *const u8), (496 as i32));
                        }
                    }
                }
            }
            ipa_assert();
            return ((22 as i32)).wrapping_neg();
        }
        gsi_ep_info = ipa_get_gsi_ep_info((((42 as i32)) as u32));
        if (!(!(gsi_ep_info).is_null())) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d MHI PROD has no ep allocated\n\0".as_ptr()) as *const u8), ((b"ipa3_mhi_init_engine\0".as_ptr()) as *const u8), (504 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d MHI PROD has no ep allocated\n\0".as_ptr()) as *const u8), ((b"ipa3_mhi_init_engine\0".as_ptr()) as *const u8), (504 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d MHI PROD has no ep allocated\n\0".as_ptr()) as *const u8), ((b"ipa3_mhi_init_engine\0".as_ptr()) as *const u8), (504 as i32));
                        }
                    }
                }
            }
            ipa_assert();
        }
        memset((((((&raw mut (gsi_scratch))) as *mut gsi_device_scratch)) as *mut core::ffi::c_void), (0 as i32), (6u64));
        (gsi_scratch).mhi_base_chan_idx_valid = ((1 as i32)) != 0;
        (gsi_scratch).mhi_base_chan_idx = (((((((*(gsi_ep_info)).ipa_gsi_chan_num) as u32)).wrapping_add(((*(params)).gsi).first_ch_idx))) as u8);
        res = gsi_write_device_scratch((*(ipa3_ctx)).gsi_dev_hdl, (((&raw mut (gsi_scratch))) as *mut gsi_device_scratch));
        if (res) != 0 {
            {
                { {
}
_printk(((b"\x013ipa_mhi %s:%d failed to write device scratch %d\n\0".as_ptr()) as *const u8), ((b"ipa3_mhi_init_engine\0".as_ptr()) as *const u8), (514 as i32), res) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi %s:%d failed to write device scratch %d\n\0".as_ptr()) as *const u8), ((b"ipa3_mhi_init_engine\0".as_ptr()) as *const u8), (514 as i32), res);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi %s:%d failed to write device scratch %d\n\0".as_ptr()) as *const u8), ((b"ipa3_mhi_init_engine\0".as_ptr()) as *const u8), (514 as i32), res);
                    }
                }
            }
            break '__lbl_fail_init_engine;
        }
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi %s:%d EXIT\n\0".as_ptr()) as *const u8), ((b"ipa3_mhi_init_engine\0".as_ptr()) as *const u8), (518 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi %s:%d EXIT\n\0".as_ptr()) as *const u8), ((b"ipa3_mhi_init_engine\0".as_ptr()) as *const u8), (518 as i32));
                }
            }
        }
        return (0 as i32);
    } // label: fail_init_engine
    return res;
    0 as i32
}

// source line 538
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_connect_mhi_pipe(mut r#in: *mut ipa_mhi_connect_params_internal, mut clnt_hdl: *mut u32) -> i32 {
    let mut ep: *mut ipa3_ep_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_ep_context);
    let mut ipa_ep_idx: i32 = 0 as i32;
    let mut res: i32 = 0 as i32;
    let mut client: u32 = 0 as u32;
    '__lbl_fail_start_channel: {
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi %s:%d ENTRY\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_mhi_pipe\0".as_ptr()) as *const u8), (546 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi %s:%d ENTRY\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_mhi_pipe\0".as_ptr()) as *const u8), (546 as i32));
                }
            }
        }
        if (((!(!(r#in).is_null()))) || ((!(!(clnt_hdl).is_null())))) {
            {
                { {
}
_printk(((b"\x013ipa_mhi %s:%d NULL args\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_mhi_pipe\0".as_ptr()) as *const u8), (549 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi %s:%d NULL args\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_mhi_pipe\0".as_ptr()) as *const u8), (549 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi %s:%d NULL args\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_mhi_pipe\0".as_ptr()) as *const u8), (549 as i32));
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        { let __lp = ((&raw mut (((*(r#in)).start).gsi).evchid)) as *mut u8; let __old = *__lp; let __nv = __old.wrapping_add((((*((((&raw mut (*(ipa3_ctx)).mhi_evid_limits)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as u8)); *__lp = __nv; __nv };
        client = (*((*(r#in)).sys)).client;
        ipa_ep_idx = ipa_get_ep_mapping(client);
        if ((ipa_ep_idx) == (((1 as i32)).wrapping_neg())) {
            {
                { {
}
_printk(((b"\x013ipa_mhi %s:%d Invalid client.\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_mhi_pipe\0".as_ptr()) as *const u8), (558 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi %s:%d Invalid client.\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_mhi_pipe\0".as_ptr()) as *const u8), (558 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi %s:%d Invalid client.\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_mhi_pipe\0".as_ptr()) as *const u8), (558 as i32));
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        ep = (((((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ipa_ep_idx) as isize))) as *mut ipa3_ep_context);
        if (((*(ep)).valid) == ((1 as i32))) {
            {
                { {
}
_printk(((b"\x013ipa_mhi %s:%d EP already allocated.\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_mhi_pipe\0".as_ptr()) as *const u8), (565 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi %s:%d EP already allocated.\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_mhi_pipe\0".as_ptr()) as *const u8), (565 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi %s:%d EP already allocated.\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_mhi_pipe\0".as_ptr()) as *const u8), (565 as i32));
                    }
                }
            }
            return ((1 as i32)).wrapping_neg();
        }
        memset(((ep) as *mut core::ffi::c_void), (0 as i32), (472 as u64));
        (*(ep)).valid = (1 as i32);
        (*(ep)).skip_ep_cfg = (*((*(r#in)).sys)).skip_ep_cfg;
        (*(ep)).client = client;
        (*(ep)).client_notify = (*((*(r#in)).sys)).notify;
        (*(ep)).r#priv = (*((*(r#in)).sys)).r#priv;
        (*(ep)).keep_ipa_awake = (*((*(r#in)).sys)).keep_ipa_awake;
        res = ipa_mhi_start_gsi_channel(client, ipa_ep_idx, (((&raw mut ((*(r#in)).start).gsi)) as *mut start_gsi_channel), (((&raw mut (*((*(r#in)).sys)).ipa_ep_cfg)) as *mut ipa_ep_cfg));
        if (res) != 0 {
            {
                { {
}
_printk(((b"\x013ipa_mhi %s:%d ipa_mhi_start_gsi_channel failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_mhi_pipe\0".as_ptr()) as *const u8), (582 as i32), res) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi %s:%d ipa_mhi_start_gsi_channel failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_mhi_pipe\0".as_ptr()) as *const u8), (582 as i32), res);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi %s:%d ipa_mhi_start_gsi_channel failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_mhi_pipe\0".as_ptr()) as *const u8), (582 as i32), res);
                    }
                }
            }
            break '__lbl_fail_start_channel;
        }
        (*(clnt_hdl)) = ((ipa_ep_idx) as u32);
        (*((((&raw mut (*(ipa3_ctx)).skip_ep_cfg_shadow)) as *mut bool)).wrapping_offset((ipa_ep_idx) as isize)) = (*(ep)).skip_ep_cfg;
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi %s:%d client %d (ep: %d) connected\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_mhi_pipe\0".as_ptr()) as *const u8), (588 as i32), client, ipa_ep_idx);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi %s:%d client %d (ep: %d) connected\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_mhi_pipe\0".as_ptr()) as *const u8), (588 as i32), client, ipa_ep_idx);
                }
            }
        }
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi %s:%d EXIT\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_mhi_pipe\0".as_ptr()) as *const u8), (590 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi %s:%d EXIT\n\0".as_ptr()) as *const u8), ((b"ipa3_connect_mhi_pipe\0".as_ptr()) as *const u8), (590 as i32));
                }
            }
        }
        return (0 as i32);
    } // label: fail_start_channel
    memset(((ep) as *mut core::ffi::c_void), (0 as i32), (472 as u64));
    return ((1 as i32)).wrapping_neg();
    0 as i32
}

// source line 614
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_disconnect_mhi_pipe(mut clnt_hdl: u32) -> i32 {
    let mut ep: *mut ipa3_ep_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_ep_context);
    let mut res: i32 = 0 as i32;
    let mut ep_cfg_ctrl: ipa_ep_cfg_ctrl = core::mem::zeroed::<ipa_ep_cfg_ctrl>();
    '__lbl_fail_reset_channel: {
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi %s:%d ENTRY\n\0".as_ptr()) as *const u8), ((b"ipa3_disconnect_mhi_pipe\0".as_ptr()) as *const u8), (620 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi %s:%d ENTRY\n\0".as_ptr()) as *const u8), ((b"ipa3_disconnect_mhi_pipe\0".as_ptr()) as *const u8), (620 as i32));
                }
            }
        }
        if ((clnt_hdl) >= ((*(ipa3_ctx)).ipa_num_pipes)) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d invalid handle %d\n\0".as_ptr()) as *const u8), ((b"ipa3_disconnect_mhi_pipe\0".as_ptr()) as *const u8), (623 as i32), clnt_hdl) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d invalid handle %d\n\0".as_ptr()) as *const u8), ((b"ipa3_disconnect_mhi_pipe\0".as_ptr()) as *const u8), (623 as i32), clnt_hdl);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d invalid handle %d\n\0".as_ptr()) as *const u8), ((b"ipa3_disconnect_mhi_pipe\0".as_ptr()) as *const u8), (623 as i32), clnt_hdl);
                        }
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        if ((((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((clnt_hdl) as isize))).valid) == ((0 as i32))) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d pipe was not connected %d\n\0".as_ptr()) as *const u8), ((b"ipa3_disconnect_mhi_pipe\0".as_ptr()) as *const u8), (628 as i32), clnt_hdl) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d pipe was not connected %d\n\0".as_ptr()) as *const u8), ((b"ipa3_disconnect_mhi_pipe\0".as_ptr()) as *const u8), (628 as i32), clnt_hdl);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d pipe was not connected %d\n\0".as_ptr()) as *const u8), ((b"ipa3_disconnect_mhi_pipe\0".as_ptr()) as *const u8), (628 as i32), clnt_hdl);
                        }
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        ep = (((((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((clnt_hdl) as isize))) as *mut ipa3_ep_context);
        if (*(ep)).ep_delay_set {
            memset((((((&raw mut (ep_cfg_ctrl))) as *mut ipa_ep_cfg_ctrl)) as *mut core::ffi::c_void), (0 as i32), (2u64));
            (ep_cfg_ctrl).ipa_ep_delay = ((0 as i32)) != 0;
            res = ipa_cfg_ep_ctrl(clnt_hdl, (((((&raw mut (ep_cfg_ctrl))) as *mut ipa_ep_cfg_ctrl)) as *const ipa_ep_cfg_ctrl));
            if (res) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d client(ep:%d) failed to remove delay res=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_disconnect_mhi_pipe\0".as_ptr()) as *const u8), (641 as i32), clnt_hdl, res) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d client(ep:%d) failed to remove delay res=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_disconnect_mhi_pipe\0".as_ptr()) as *const u8), (641 as i32), clnt_hdl, res);
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d client(ep:%d) failed to remove delay res=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_disconnect_mhi_pipe\0".as_ptr()) as *const u8), (641 as i32), clnt_hdl, res);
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
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d client (ep: %d) delay removed\n\0".as_ptr()) as *const u8), ((b"ipa3_disconnect_mhi_pipe\0".as_ptr()) as *const u8), (644 as i32), clnt_hdl);
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d client (ep: %d) delay removed\n\0".as_ptr()) as *const u8), ((b"ipa3_disconnect_mhi_pipe\0".as_ptr()) as *const u8), (644 as i32), clnt_hdl);
                            }
                        }
                    }
                }
                (*(ep)).ep_delay_set = ((0 as i32)) != 0;
            }
        }
        res = gsi_dealloc_channel((*(ep)).gsi_chan_hdl);
        if (res) != 0 {
            {
                { {
}
_printk(((b"\x013ipa %s:%d gsi_dealloc_channel failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_disconnect_mhi_pipe\0".as_ptr()) as *const u8), (651 as i32), res) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d gsi_dealloc_channel failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_disconnect_mhi_pipe\0".as_ptr()) as *const u8), (651 as i32), res);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d gsi_dealloc_channel failed %d\n\0".as_ptr()) as *const u8), ((b"ipa3_disconnect_mhi_pipe\0".as_ptr()) as *const u8), (651 as i32), res);
                        }
                    }
                }
            }
            break '__lbl_fail_reset_channel;
        }
        (*(ep)).valid = (0 as i32);
        ipa3_delete_dflt_flt_rules(clnt_hdl);
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi %s:%d client (ep: %d) disconnected\n\0".as_ptr()) as *const u8), ((b"ipa3_disconnect_mhi_pipe\0".as_ptr()) as *const u8), (658 as i32), clnt_hdl);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi %s:%d client (ep: %d) disconnected\n\0".as_ptr()) as *const u8), ((b"ipa3_disconnect_mhi_pipe\0".as_ptr()) as *const u8), (658 as i32), clnt_hdl);
                }
            }
        }
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi %s:%d EXIT\n\0".as_ptr()) as *const u8), ((b"ipa3_disconnect_mhi_pipe\0".as_ptr()) as *const u8), (659 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi %s:%d EXIT\n\0".as_ptr()) as *const u8), ((b"ipa3_disconnect_mhi_pipe\0".as_ptr()) as *const u8), (659 as i32));
                }
            }
        }
        return (0 as i32);
    } // label: fail_reset_channel
    return res;
    0 as i32
}

// source line 667
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_mhi_resume_channels_internal(mut client: u32, mut LPTransitionRejected: bool, mut brstmode_enabled: bool, mut ch_scratch: gsi_channel_scratch, mut index: u8, mut is_switch_to_dbmode: bool) -> i32 {
    let mut res: i32 = 0 as i32;
    let mut ipa_ep_idx: i32 = 0 as i32;
    let mut ep: *mut ipa3_ep_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_ep_context);
    let mut gsi_ch_scratch: gsi_channel_scratch = core::mem::zeroed::<gsi_channel_scratch>();
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi %s:%d ENTRY\n\0".as_ptr()) as *const u8), ((b"ipa3_mhi_resume_channels_internal\0".as_ptr()) as *const u8), (677 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi %s:%d ENTRY\n\0".as_ptr()) as *const u8), ((b"ipa3_mhi_resume_channels_internal\0".as_ptr()) as *const u8), (677 as i32));
            }
        }
    }
    ipa_ep_idx = ipa_get_ep_mapping(client);
    if ((ipa_ep_idx) < ((0 as i32))) {
        {
            { {
}
_printk(((b"\x013ipa_mhi %s:%d Invalid client %d\n\0".as_ptr()) as *const u8), ((b"ipa3_mhi_resume_channels_internal\0".as_ptr()) as *const u8), (681 as i32), client) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi %s:%d Invalid client %d\n\0".as_ptr()) as *const u8), ((b"ipa3_mhi_resume_channels_internal\0".as_ptr()) as *const u8), (681 as i32), client);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi %s:%d Invalid client %d\n\0".as_ptr()) as *const u8), ((b"ipa3_mhi_resume_channels_internal\0".as_ptr()) as *const u8), (681 as i32), client);
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    ep = (((((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ipa_ep_idx) as isize))) as *mut ipa3_ep_context);
    if (((((brstmode_enabled) as i32)) != 0) && ((!(LPTransitionRejected)))) {
        res = gsi_read_channel_scratch((*(ep)).gsi_chan_hdl, (((&raw mut (gsi_ch_scratch))) as *mut gsi_channel_scratch));
        if (res) != 0 {
            {
                { {
}
_printk(((b"\x013ipa_mhi %s:%d read ch scratch fail %d\n\0".as_ptr()) as *const u8), ((b"ipa3_mhi_resume_channels_internal\0".as_ptr()) as *const u8), (691 as i32), res) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi %s:%d read ch scratch fail %d\n\0".as_ptr()) as *const u8), ((b"ipa3_mhi_resume_channels_internal\0".as_ptr()) as *const u8), (691 as i32), res);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi %s:%d read ch scratch fail %d\n\0".as_ptr()) as *const u8), ((b"ipa3_mhi_resume_channels_internal\0".as_ptr()) as *const u8), (691 as i32), res);
                    }
                }
            }
            return res;
        }
        if ((((client) < ((((134 as i32)) as u32)))) && (((((client) & ((((1 as i32)) as u32)))) == ((0 as u32))))) {
            if is_switch_to_dbmode {
                gsi_mhi_channel_scratch::__bf_set_polling_mode((((&raw mut (ch_scratch).mhi)) as *mut gsi_mhi_channel_scratch), (0 as u32));
            } else {
                gsi_mhi_channel_scratch::__bf_set_polling_mode((((&raw mut (ch_scratch).mhi)) as *mut gsi_mhi_channel_scratch), gsi_mhi_channel_scratch::__bf_get_polling_mode((((&raw mut (gsi_ch_scratch).mhi)) as *const gsi_mhi_channel_scratch)));
            }
        } else {
            gsi_mhi_channel_scratch::__bf_set_polling_mode((((&raw mut (ch_scratch).mhi)) as *mut gsi_mhi_channel_scratch), gsi_mhi_channel_scratch::__bf_get_polling_mode((((&raw mut (gsi_ch_scratch).mhi)) as *const gsi_mhi_channel_scratch)));
        }
        res = gsi_update_mhi_channel_scratch((*(ep)).gsi_chan_hdl, core::ptr::read_unaligned(((&raw mut (ch_scratch).mhi)) as *const gsi_mhi_channel_scratch));
        if (res) != 0 {
            {
                { {
}
_printk(((b"\x013ipa_mhi %s:%d write ch scratch fail %d\n\0".as_ptr()) as *const u8), ((b"ipa3_mhi_resume_channels_internal\0".as_ptr()) as *const u8), (732 as i32), res) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi %s:%d write ch scratch fail %d\n\0".as_ptr()) as *const u8), ((b"ipa3_mhi_resume_channels_internal\0".as_ptr()) as *const u8), (732 as i32), res);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi %s:%d write ch scratch fail %d\n\0".as_ptr()) as *const u8), ((b"ipa3_mhi_resume_channels_internal\0".as_ptr()) as *const u8), (732 as i32), res);
                    }
                }
            }
            return res;
        }
    }
    res = gsi_start_channel((*(ep)).gsi_chan_hdl);
    if (res) != 0 {
        {
            { {
}
_printk(((b"\x013ipa_mhi %s:%d failed to resume channel error %d\n\0".as_ptr()) as *const u8), ((b"ipa3_mhi_resume_channels_internal\0".as_ptr()) as *const u8), (739 as i32), res) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi %s:%d failed to resume channel error %d\n\0".as_ptr()) as *const u8), ((b"ipa3_mhi_resume_channels_internal\0".as_ptr()) as *const u8), (739 as i32), res);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi %s:%d failed to resume channel error %d\n\0".as_ptr()) as *const u8), ((b"ipa3_mhi_resume_channels_internal\0".as_ptr()) as *const u8), (739 as i32), res);
                }
            }
        }
        return res;
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi %s:%d EXIT\n\0".as_ptr()) as *const u8), ((b"ipa3_mhi_resume_channels_internal\0".as_ptr()) as *const u8), (743 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi %s:%d EXIT\n\0".as_ptr()) as *const u8), ((b"ipa3_mhi_resume_channels_internal\0".as_ptr()) as *const u8), (743 as i32));
            }
        }
    }
    return (0 as i32);
}

// source line 748
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_mhi_query_ch_info(mut client: u32, mut ch_info: *mut gsi_chan_info) -> i32 {
    let mut ipa_ep_idx: i32 = 0 as i32;
    let mut res: i32 = 0 as i32;
    let mut ep: *mut ipa3_ep_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_ep_context);
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi %s:%d ENTRY\n\0".as_ptr()) as *const u8), ((b"ipa3_mhi_query_ch_info\0".as_ptr()) as *const u8), (755 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi %s:%d ENTRY\n\0".as_ptr()) as *const u8), ((b"ipa3_mhi_query_ch_info\0".as_ptr()) as *const u8), (755 as i32));
            }
        }
    }
    ipa_ep_idx = ipa_get_ep_mapping(client);
    if ((ipa_ep_idx) < ((0 as i32))) {
        {
            { {
}
_printk(((b"\x013ipa_mhi %s:%d Invalid client %d\n\0".as_ptr()) as *const u8), ((b"ipa3_mhi_query_ch_info\0".as_ptr()) as *const u8), (759 as i32), client) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi %s:%d Invalid client %d\n\0".as_ptr()) as *const u8), ((b"ipa3_mhi_query_ch_info\0".as_ptr()) as *const u8), (759 as i32), client);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi %s:%d Invalid client %d\n\0".as_ptr()) as *const u8), ((b"ipa3_mhi_query_ch_info\0".as_ptr()) as *const u8), (759 as i32), client);
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    ep = (((((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ipa_ep_idx) as isize))) as *mut ipa3_ep_context);
    res = gsi_query_channel_info((*(ep)).gsi_chan_hdl, ch_info);
    if (res) != 0 {
        {
            { {
}
_printk(((b"\x013ipa_mhi %s:%d gsi_query_channel_info failed\n\0".as_ptr()) as *const u8), ((b"ipa3_mhi_query_ch_info\0".as_ptr()) as *const u8), (765 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi %s:%d gsi_query_channel_info failed\n\0".as_ptr()) as *const u8), ((b"ipa3_mhi_query_ch_info\0".as_ptr()) as *const u8), (765 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi %s:%d gsi_query_channel_info failed\n\0".as_ptr()) as *const u8), ((b"ipa3_mhi_query_ch_info\0".as_ptr()) as *const u8), (765 as i32));
                }
            }
        }
        return res;
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi %s:%d EXIT\n\0".as_ptr()) as *const u8), ((b"ipa3_mhi_query_ch_info\0".as_ptr()) as *const u8), (769 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi %s:%d EXIT\n\0".as_ptr()) as *const u8), ((b"ipa3_mhi_query_ch_info\0".as_ptr()) as *const u8), (769 as i32));
            }
        }
    }
    return (0 as i32);
}

// source line 774
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_has_open_aggr_frame(mut client: u32) -> bool {
    let mut aggr_state_active: u32 = 0 as u32;
    let mut ipa_ep_idx: i32 = ipa_get_ep_mapping(client);
    if ((ipa_ep_idx) == (((1 as i32)).wrapping_neg())) {
        ipa_assert();
        return ((0 as i32)) != 0;
    }
    if (((*(ipa3_ctx)).ipa_hw_type) >= ((((21 as i32)) as u32))) {
        aggr_state_active = ipahal_read_ep_reg((((132 as i32)) as u32), ((ipa_ep_idx) as u32));
    } else {
        aggr_state_active = ipahal_read_reg((((29 as i32)) as u32));
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi %s:%d IPA_STATE_AGGR_ACTIVE_OFST 0x%x, ep_idx %d\n\0".as_ptr()) as *const u8), ((b"ipa3_has_open_aggr_frame\0".as_ptr()) as *const u8), (795 as i32), ipa_ep_idx, aggr_state_active);
            }
        }
    }
    return ipahal_test_ep_bit(aggr_state_active, ((ipa_ep_idx) as u32));
}

// source line 801
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_mhi_destroy_channel(mut client: u32) -> i32 {
    let mut res: i32 = 0 as i32;
    let mut ipa_ep_idx: i32 = 0 as i32;
    let mut ep: *mut ipa3_ep_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_ep_context);
    let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut log_info__1: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut log_info__2: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    '__lbl_fail: {
        ipa_ep_idx = ipa_get_ep_mapping(client);
        if ((ipa_ep_idx) < ((0 as i32))) {
            {
                { {
}
_printk(((b"\x013ipa_mhi %s:%d Invalid client %d\n\0".as_ptr()) as *const u8), ((b"ipa3_mhi_destroy_channel\0".as_ptr()) as *const u8), (809 as i32), client) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi %s:%d Invalid client %d\n\0".as_ptr()) as *const u8), ((b"ipa3_mhi_destroy_channel\0".as_ptr()) as *const u8), (809 as i32), client);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi %s:%d Invalid client %d\n\0".as_ptr()) as *const u8), ((b"ipa3_mhi_destroy_channel\0".as_ptr()) as *const u8), (809 as i32), client);
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        ep = (((((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ipa_ep_idx) as isize))) as *mut ipa3_ep_context);
        {
            (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_mhi.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_mhi.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_mhi.c\0".as_ptr()) as *mut u8) });
            (log_info).line = (814 as i32);
            (log_info).r#type = (0 as u32);
            (log_info).id_string = (if ((((client) < ((0 as u32)))) || (((client) >= ((((134 as i32)) as u32))))) { ((b"Invalid Client\0".as_ptr()) as *const u8) } else { (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((client) as isize)) });
            ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
        }
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi %s:%d reset event ring (hdl: %lu, ep: %d)\n\0".as_ptr()) as *const u8), ((b"ipa3_mhi_destroy_channel\0".as_ptr()) as *const u8), (817 as i32), (*(ep)).gsi_evt_ring_hdl, ipa_ep_idx);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi %s:%d reset event ring (hdl: %lu, ep: %d)\n\0".as_ptr()) as *const u8), ((b"ipa3_mhi_destroy_channel\0".as_ptr()) as *const u8), (817 as i32), (*(ep)).gsi_evt_ring_hdl, ipa_ep_idx);
                }
            }
        }
        res = gsi_reset_evt_ring((*(ep)).gsi_evt_ring_hdl);
        if (res) != 0 {
            {
                { {
}
_printk(((b"\x013ipa %s:%d  failed to reset evt ring %lu, err %d\n\0".as_ptr()) as *const u8), ((b"ipa3_mhi_destroy_channel\0".as_ptr()) as *const u8), (822 as i32), (*(ep)).gsi_evt_ring_hdl, res) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d  failed to reset evt ring %lu, err %d\n\0".as_ptr()) as *const u8), ((b"ipa3_mhi_destroy_channel\0".as_ptr()) as *const u8), (822 as i32), (*(ep)).gsi_evt_ring_hdl, res);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d  failed to reset evt ring %lu, err %d\n\0".as_ptr()) as *const u8), ((b"ipa3_mhi_destroy_channel\0".as_ptr()) as *const u8), (822 as i32), (*(ep)).gsi_evt_ring_hdl, res);
                        }
                    }
                }
            }
            break '__lbl_fail;
        }
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_mhi %s:%d dealloc event ring (hdl: %lu, ep: %d)\n\0".as_ptr()) as *const u8), ((b"ipa3_mhi_destroy_channel\0".as_ptr()) as *const u8), (827 as i32), (*(ep)).gsi_evt_ring_hdl, ipa_ep_idx);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_mhi %s:%d dealloc event ring (hdl: %lu, ep: %d)\n\0".as_ptr()) as *const u8), ((b"ipa3_mhi_destroy_channel\0".as_ptr()) as *const u8), (827 as i32), (*(ep)).gsi_evt_ring_hdl, ipa_ep_idx);
                }
            }
        }
        res = gsi_dealloc_evt_ring((*(ep)).gsi_evt_ring_hdl);
        if (res) != 0 {
            {
                { {
}
_printk(((b"\x013ipa %s:%d dealloc evt ring %lu failed, err %d\n\0".as_ptr()) as *const u8), ((b"ipa3_mhi_destroy_channel\0".as_ptr()) as *const u8), (833 as i32), (*(ep)).gsi_evt_ring_hdl, res) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d dealloc evt ring %lu failed, err %d\n\0".as_ptr()) as *const u8), ((b"ipa3_mhi_destroy_channel\0".as_ptr()) as *const u8), (833 as i32), (*(ep)).gsi_evt_ring_hdl, res);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d dealloc evt ring %lu failed, err %d\n\0".as_ptr()) as *const u8), ((b"ipa3_mhi_destroy_channel\0".as_ptr()) as *const u8), (833 as i32), (*(ep)).gsi_evt_ring_hdl, res);
                        }
                    }
                }
            }
            break '__lbl_fail;
        }
        {
            (log_info__1).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_mhi.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_mhi.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_mhi.c\0".as_ptr()) as *mut u8) });
            (log_info__1).line = (837 as i32);
            (log_info__1).r#type = (0 as u32);
            (log_info__1).id_string = (if ((((client) < ((0 as u32)))) || (((client) >= ((((134 as i32)) as u32))))) { ((b"Invalid Client\0".as_ptr()) as *const u8) } else { (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((client) as isize)) });
            ipa3_dec_client_disable_clks((((&raw mut (log_info__1))) as *mut ipa_active_client_logging_info));
        }
        return (0 as i32);
    } // label: fail
    {
        (log_info__2).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_mhi.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_mhi.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_mhi.c\0".as_ptr()) as *mut u8) });
        (log_info__2).line = (840 as i32);
        (log_info__2).r#type = (0 as u32);
        (log_info__2).id_string = (if ((((client) < ((0 as u32)))) || (((client) >= ((((134 as i32)) as u32))))) { ((b"Invalid Client\0".as_ptr()) as *const u8) } else { (*((((&raw mut (ipa_clients_strings))) as *mut *const u8)).wrapping_offset((client) as isize)) });
        ipa3_dec_client_disable_clks((((&raw mut (log_info__2))) as *mut ipa_active_client_logging_info));
    }
    return res;
    0 as i32
}

