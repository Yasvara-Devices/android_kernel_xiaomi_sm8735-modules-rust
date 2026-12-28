// ===========================================================================
// LAYER 1: Module Core Logic — ipa_eth_i
// Source: qcom/opensource/dataipa/drivers/platform/msm/ipa/ipa_v3/ipa_eth_i.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa3_eth_connect: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa3_eth_connect ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa3_eth_disconnect: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa3_eth_disconnect ; .previous");

// source line 61
unsafe extern "C" fn ipa3_eth_save_client_mapping(mut pipe: *mut ipa_eth_client_pipe_info, mut r#type: u32, mut id: i32, mut pipe_id: i32, mut ch_id: i32) {
    let mut client_info: *mut ipa_eth_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_eth_client);
    let mut client_type: u32 = 0 as u32;
    let mut inst_id: u8 = 0 as u8;
    let mut pipe_hdl: u8 = 0 as u8;
    let mut eth_info: *mut ipa3_eth_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_eth_info);
    client_info = (*(pipe)).client_info;
    client_type = (*(client_info)).client_type;
    inst_id = (*(client_info)).inst_id;
    pipe_hdl = (((*(pipe)).pipe_hdl) as u8);
    eth_info = (((((((((((&raw mut (*(ipa3_ctx)).eth_info)) as *mut [ipa3_eth_info; 2])).wrapping_offset((client_type) as isize))) as *mut ipa3_eth_info)).wrapping_offset((inst_id) as isize))) as *mut ipa3_eth_info);
    if (!(((*((((&raw mut (*(eth_info)).map)) as *mut ipa_eth_client_mapping)).wrapping_offset((id) as isize))).valid)) {
        { let __lp = ((&raw mut (*(eth_info)).num_ch)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        ((*((((&raw mut (*(eth_info)).map)) as *mut ipa_eth_client_mapping)).wrapping_offset((id) as isize))).r#type = r#type;
        ((*((((&raw mut (*(eth_info)).map)) as *mut ipa_eth_client_mapping)).wrapping_offset((id) as isize))).pipe_id = pipe_id;
        ((*((((&raw mut (*(eth_info)).map)) as *mut ipa_eth_client_mapping)).wrapping_offset((id) as isize))).ch_id = ch_id;
        ((*((((&raw mut (*(eth_info)).map)) as *mut ipa_eth_client_mapping)).wrapping_offset((id) as isize))).valid = ((1 as i32)) != 0;
        ((*((((&raw mut (*(eth_info)).map)) as *mut ipa_eth_client_mapping)).wrapping_offset((id) as isize))).pipe_hdl = ((pipe_hdl) as i32);
    }
}

// source line 86
unsafe extern "C" fn ipa3_eth_release_client_mapping(mut pipe: *mut ipa_eth_client_pipe_info, mut id: i32) {
    let mut client_info: *mut ipa_eth_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_eth_client);
    let mut client_type: u32 = 0 as u32;
    let mut inst_id: u8 = 0 as u8;
    let mut pipe_hdl: u8 = 0 as u8;
    let mut eth_info: *mut ipa3_eth_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_eth_info);
    client_info = (*(pipe)).client_info;
    client_type = (*(client_info)).client_type;
    inst_id = (*(client_info)).inst_id;
    pipe_hdl = (((*(pipe)).pipe_hdl) as u8);
    eth_info = (((((((((((&raw mut (*(ipa3_ctx)).eth_info)) as *mut [ipa3_eth_info; 2])).wrapping_offset((client_type) as isize))) as *mut ipa3_eth_info)).wrapping_offset((inst_id) as isize))) as *mut ipa3_eth_info);
    if ((*((((&raw mut (*(eth_info)).map)) as *mut ipa_eth_client_mapping)).wrapping_offset((id) as isize))).valid {
        { let __lp = ((&raw mut (*(eth_info)).num_ch)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
        ((*((((&raw mut (*(eth_info)).map)) as *mut ipa_eth_client_mapping)).wrapping_offset((id) as isize))).r#type = (0 as u32);
        ((*((((&raw mut (*(eth_info)).map)) as *mut ipa_eth_client_mapping)).wrapping_offset((id) as isize))).pipe_id = (0 as i32);
        ((*((((&raw mut (*(eth_info)).map)) as *mut ipa_eth_client_mapping)).wrapping_offset((id) as isize))).ch_id = (0 as i32);
        ((*((((&raw mut (*(eth_info)).map)) as *mut ipa_eth_client_mapping)).wrapping_offset((id) as isize))).valid = ((0 as i32)) != 0;
        ((*((((&raw mut (*(eth_info)).map)) as *mut ipa_eth_client_mapping)).wrapping_offset((id) as isize))).pipe_hdl = (0 as i32);
    }
}

// source line 110
unsafe extern "C" fn ipa3_eth_uc_init_peripheral(mut init: bool, mut protocol: u8, mut per_base: u64) -> i32 {
    let mut cmd: ipa_mem_buffer = core::mem::zeroed::<ipa_mem_buffer>();
    let mut command: u32 = 0 as u32;
    let mut result: i32 = 0 as i32;
    if init {
        let mut cmd_data: *mut IpaHwPeripheralInitCmdData_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut IpaHwPeripheralInitCmdData_t);
        (cmd).size = (((12u64)) as u32);
        (cmd).base = dma_alloc_coherent((*(ipa3_ctx)).uc_pdev, (((cmd).size) as u64), (((&raw mut (cmd).phys_base)) as *mut u64), (3264 as u32));
        if (((cmd).base) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d fail to get DMA memory.\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_uc_init_peripheral\0".as_ptr()) as *const u8), (124 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to get DMA memory.\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_uc_init_peripheral\0".as_ptr()) as *const u8), (124 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to get DMA memory.\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_uc_init_peripheral\0".as_ptr()) as *const u8), (124 as i32));
                        }
                    }
                }
            }
            return ((12 as i32)).wrapping_neg();
        }
        cmd_data = (((cmd).base) as *mut IpaHwPeripheralInitCmdData_t);
        core::ptr::write_unaligned(((&raw mut (*(cmd_data)).protocol)) as *mut u32, ((protocol) as u32));
        if ((((protocol) as i32)) == ((1 as i32))) {
            core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(cmd_data)).Init_params)) as *mut IpaHwPeripheralInitCmd)).AqcInit_params)) as *mut IpaHwAQCInitCmdData_t)).periph_baddr_lsb)) as *mut u32, ((((per_base) & ((((4294967295 as u32)) as u64)))) as u32));
            core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(cmd_data)).Init_params)) as *mut IpaHwPeripheralInitCmd)).AqcInit_params)) as *mut IpaHwAQCInitCmdData_t)).periph_baddr_msb)) as *mut u32, ((((((per_base) >> (((16 as i32)) as u32))) >> (((16 as i32)) as u32))) as u32));
        }
        command = (((195 as i32)) as u32);
    } else {
        let mut cmd_data: *mut IpaHwPeripheralDeinitCmdData_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut IpaHwPeripheralDeinitCmdData_t);
        (cmd).size = (((8u64)) as u32);
        (cmd).base = dma_alloc_coherent((*(ipa3_ctx)).uc_pdev, (((cmd).size) as u64), (((&raw mut (cmd).phys_base)) as *mut u64), (3264 as u32));
        if (((cmd).base) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d fail to get DMA memory.\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_uc_init_peripheral\0".as_ptr()) as *const u8), (144 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to get DMA memory.\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_uc_init_peripheral\0".as_ptr()) as *const u8), (144 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to get DMA memory.\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_uc_init_peripheral\0".as_ptr()) as *const u8), (144 as i32));
                        }
                    }
                }
            }
            return ((12 as i32)).wrapping_neg();
        }
        cmd_data = (((cmd).base) as *mut IpaHwPeripheralDeinitCmdData_t);
        core::ptr::write_unaligned(((&raw mut (*(cmd_data)).protocol)) as *mut u32, ((protocol) as u32));
        if ((((protocol) as i32)) == ((1 as i32))) {
            core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(cmd_data)).PeripheralDeinit_params)) as *mut IpaHwPeripheralDeinitCmd)).AqcDeinit_params)) as *mut IpaHwAQCDeinitCmdData_t)).reserved)) as *mut u32, (0 as u32));
        }
        command = (((196 as i32)) as u32);
    }
    {
        let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
        (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_eth_i.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_eth_i.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_eth_i.c\0".as_ptr()) as *mut u8) });
        (log_info).line = (156 as i32);
        (log_info).r#type = (((1 as i32)) as u32);
        (log_info).id_string = ((b"ipa3_eth_uc_init_peripheral\0".as_ptr()) as *const u8);
        ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
    }
    result = ipa3_uc_send_cmd((((cmd).phys_base) as u32), command, (((192 as i32)) as u32), ((0 as i32)) != 0, (((3000 as i32)) as u64));
    if (result) != 0 {
        {
            { {
}
_printk(((b"\x013ipa %s:%d fail to %s uc\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_uc_init_peripheral\0".as_ptr()) as *const u8), (164 as i32), (if (((init) as i32)) != 0 { ((b"init\0".as_ptr()) as *mut u8) } else { ((b"deinit\0".as_ptr()) as *mut u8) })) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to %s uc\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_uc_init_peripheral\0".as_ptr()) as *const u8), (164 as i32), (if (((init) as i32)) != 0 { ((b"init\0".as_ptr()) as *mut u8) } else { ((b"deinit\0".as_ptr()) as *mut u8) }));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to %s uc\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_uc_init_peripheral\0".as_ptr()) as *const u8), (164 as i32), (if (((init) as i32)) != 0 { ((b"init\0".as_ptr()) as *mut u8) } else { ((b"deinit\0".as_ptr()) as *mut u8) }));
                    }
                }
            }
        }
    }
    dma_free_coherent((*(ipa3_ctx)).uc_pdev, (((cmd).size) as u64), (cmd).base, (cmd).phys_base);
    {
        let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
        (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_eth_i.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_eth_i.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_eth_i.c\0".as_ptr()) as *mut u8) });
        (log_info).line = (169 as i32);
        (log_info).r#type = (((1 as i32)) as u32);
        (log_info).id_string = ((b"ipa3_eth_uc_init_peripheral\0".as_ptr()) as *const u8);
        ipa3_dec_client_disable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
    }
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_uc_init_peripheral\0".as_ptr()) as *const u8), (171 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_uc_init_peripheral\0".as_ptr()) as *const u8), (171 as i32));
                }
            }
        }
    }
    return result;
}

// source line 175
unsafe extern "C" fn ipa3_eth_config_uc(mut init: bool, mut protocol: u8, mut dir: u8, mut gsi_ch: u8, mut peripheral_ch: u8) -> i32 {
    let mut cmd: ipa_mem_buffer = core::mem::zeroed::<ipa_mem_buffer>();
    let mut command: u32 = 0 as u32;
    let mut result: i32 = 0 as i32;
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d config uc %s\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_config_uc\0".as_ptr()) as *const u8), (185 as i32), (if (((init) as i32)) != 0 { ((b"init\0".as_ptr()) as *mut u8) } else { ((b"Deinit\0".as_ptr()) as *mut u8) }));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d config uc %s\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_config_uc\0".as_ptr()) as *const u8), (185 as i32), (if (((init) as i32)) != 0 { ((b"init\0".as_ptr()) as *mut u8) } else { ((b"Deinit\0".as_ptr()) as *mut u8) }));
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
_printk(((b"\x013ipa %s:%d dma_alloc_coherent failed\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_config_uc\0".as_ptr()) as *const u8), (193 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d dma_alloc_coherent failed\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_config_uc\0".as_ptr()) as *const u8), (193 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d dma_alloc_coherent failed\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_config_uc\0".as_ptr()) as *const u8), (193 as i32));
                        }
                    }
                }
            }
            return ((12 as i32)).wrapping_neg();
        }
        cmd_data = (((cmd).base) as *mut IpaHwOffloadSetUpCmdData_t_v4_0);
        core::ptr::write_unaligned(((&raw mut (*(cmd_data)).protocol)) as *mut u32, ((protocol) as u32));
        match ((((protocol) as i32)) as i128) {
            1 => '__kf_sw_1: {
                core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(cmd_data)).SetupCh_params)) as *mut uc_channel_setup_cmd_hw)).aqc_params)) as *mut uc_channel_setup_cmd_hw_aqc)).dir)) as *mut u8, dir);
                core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(cmd_data)).SetupCh_params)) as *mut uc_channel_setup_cmd_hw)).aqc_params)) as *mut uc_channel_setup_cmd_hw_aqc)).gsi_ch)) as *mut u8, gsi_ch);
                core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(cmd_data)).SetupCh_params)) as *mut uc_channel_setup_cmd_hw)).aqc_params)) as *mut uc_channel_setup_cmd_hw_aqc)).aqc_ch)) as *mut u8, peripheral_ch);
                break '__kf_sw_1;
            },
            9 => '__kf_sw_1: {
                core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(cmd_data)).SetupCh_params)) as *mut uc_channel_setup_cmd_hw)).rtk_params)) as *mut uc_channel_setup_cmd_hw_rtk)).dir)) as *mut u8, dir);
                core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(cmd_data)).SetupCh_params)) as *mut uc_channel_setup_cmd_hw)).rtk_params)) as *mut uc_channel_setup_cmd_hw_rtk)).gsi_ch)) as *mut u8, gsi_ch);
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d Unsupported protocol%d\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_config_uc\0".as_ptr()) as *const u8), (209 as i32), ((protocol) as i32)) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Unsupported protocol%d\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_config_uc\0".as_ptr()) as *const u8), (209 as i32), ((protocol) as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Unsupported protocol%d\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_config_uc\0".as_ptr()) as *const u8), (209 as i32), ((protocol) as i32));
                            }
                        }
                    }
                }
            },
        }
        command = (((193 as i32)) as u32);
    } else {
        let mut cmd_data: *mut IpaHwOffloadCommonChCmdData_t_v4_0 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut IpaHwOffloadCommonChCmdData_t_v4_0);
        (cmd).size = (((8u64)) as u32);
        (cmd).base = dma_alloc_coherent((*(ipa3_ctx)).uc_pdev, (((cmd).size) as u64), (((&raw mut (cmd).phys_base)) as *mut u64), (3264 as u32));
        if (((cmd).base) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d dma_alloc_coherent failed\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_config_uc\0".as_ptr()) as *const u8), (220 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d dma_alloc_coherent failed\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_config_uc\0".as_ptr()) as *const u8), (220 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d dma_alloc_coherent failed\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_config_uc\0".as_ptr()) as *const u8), (220 as i32));
                        }
                    }
                }
            }
            return ((12 as i32)).wrapping_neg();
        }
        cmd_data = (((cmd).base) as *mut IpaHwOffloadCommonChCmdData_t_v4_0);
        core::ptr::write_unaligned(((&raw mut (*(cmd_data)).protocol)) as *mut u32, ((protocol) as u32));
        match ((((protocol) as i32)) as i128) {
            1 => '__kf_sw_2: {
                core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(cmd_data)).CommonCh_params)) as *mut uc_channel_teardown_cmd_hw)).aqc_params)) as *mut uc_channel_teardown_cmd_hw_aqc)).gsi_ch)) as *mut u8, gsi_ch);
                break '__kf_sw_2;
            },
            9 => '__kf_sw_2: {
                core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(cmd_data)).CommonCh_params)) as *mut uc_channel_teardown_cmd_hw)).rtk_params)) as *mut uc_channel_teardown_cmd_hw_rtk)).gsi_ch)) as *mut u8, gsi_ch);
                break '__kf_sw_2;
            },
            _ => '__kf_sw_2: {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d Unsupported protocol%d\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_config_uc\0".as_ptr()) as *const u8), (235 as i32), ((protocol) as i32)) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Unsupported protocol%d\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_config_uc\0".as_ptr()) as *const u8), (235 as i32), ((protocol) as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Unsupported protocol%d\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_config_uc\0".as_ptr()) as *const u8), (235 as i32), ((protocol) as i32));
                            }
                        }
                    }
                }
            },
        }
        core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (*(cmd_data)).CommonCh_params)) as *mut uc_channel_teardown_cmd_hw)).rtk_params)) as *mut uc_channel_teardown_cmd_hw_rtk)).gsi_ch)) as *mut u8, gsi_ch);
        command = (((194 as i32)) as u32);
    }
    {
        let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
        (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_eth_i.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_eth_i.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_eth_i.c\0".as_ptr()) as *mut u8) });
        (log_info).line = (241 as i32);
        (log_info).r#type = (((1 as i32)) as u32);
        (log_info).id_string = ((b"ipa3_eth_config_uc\0".as_ptr()) as *const u8);
        ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
    }
    result = ipa3_uc_send_cmd((((cmd).phys_base) as u32), command, (((192 as i32)) as u32), ((0 as i32)) != 0, (((3000 as i32)) as u64));
    if (result) != 0 {
        { {
}
_printk(((b"\x013ipa %s:%d fail to %s uc for %s gsi channel %d\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_config_uc\0".as_ptr()) as *const u8), (247 as i32), (if (((init) as i32)) != 0 { ((b"init\0".as_ptr()) as *mut u8) } else { ((b"deinit\0".as_ptr()) as *mut u8) }), (if ((((dir) as i32)) == ((0 as i32))) { ((b"Rx\0".as_ptr()) as *mut u8) } else { ((b"Tx\0".as_ptr()) as *mut u8) }), ((gsi_ch) as i32)) };
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to %s uc for %s gsi channel %d\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_config_uc\0".as_ptr()) as *const u8), (247 as i32), (if (((init) as i32)) != 0 { ((b"init\0".as_ptr()) as *mut u8) } else { ((b"deinit\0".as_ptr()) as *mut u8) }), (if ((((dir) as i32)) == ((0 as i32))) { ((b"Rx\0".as_ptr()) as *mut u8) } else { ((b"Tx\0".as_ptr()) as *mut u8) }), ((gsi_ch) as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to %s uc for %s gsi channel %d\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_config_uc\0".as_ptr()) as *const u8), (247 as i32), (if (((init) as i32)) != 0 { ((b"init\0".as_ptr()) as *mut u8) } else { ((b"deinit\0".as_ptr()) as *mut u8) }), (if ((((dir) as i32)) == ((0 as i32))) { ((b"Rx\0".as_ptr()) as *mut u8) } else { ((b"Tx\0".as_ptr()) as *mut u8) }), ((gsi_ch) as i32));
                }
            }
        }
    }
    dma_free_coherent((*(ipa3_ctx)).uc_pdev, (((cmd).size) as u64), (cmd).base, (cmd).phys_base);
    {
        let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
        (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_eth_i.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_eth_i.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_eth_i.c\0".as_ptr()) as *mut u8) });
        (log_info).line = (250 as i32);
        (log_info).r#type = (((1 as i32)) as u32);
        (log_info).id_string = ((b"ipa3_eth_config_uc\0".as_ptr()) as *const u8);
        ipa3_dec_client_disable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
    }
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_config_uc\0".as_ptr()) as *const u8), (252 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_config_uc\0".as_ptr()) as *const u8), (252 as i32));
                }
            }
        }
    }
    return result;
}

// source line 257
unsafe extern "C" fn ipa_eth_gsi_evt_ring_err_cb(mut notify: *mut gsi_evt_err_notify) {
    match (((*(notify)).evt_id) as i128) {
        0 => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x013ipa %s:%d Got GSI_EVT_OUT_OF_BUFFERS_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_eth_gsi_evt_ring_err_cb\0".as_ptr()) as *const u8), (261 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Got GSI_EVT_OUT_OF_BUFFERS_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_eth_gsi_evt_ring_err_cb\0".as_ptr()) as *const u8), (261 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Got GSI_EVT_OUT_OF_BUFFERS_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_eth_gsi_evt_ring_err_cb\0".as_ptr()) as *const u8), (261 as i32));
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
_printk(((b"\x013ipa %s:%d Got GSI_EVT_OUT_OF_RESOURCES_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_eth_gsi_evt_ring_err_cb\0".as_ptr()) as *const u8), (264 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Got GSI_EVT_OUT_OF_RESOURCES_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_eth_gsi_evt_ring_err_cb\0".as_ptr()) as *const u8), (264 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Got GSI_EVT_OUT_OF_RESOURCES_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_eth_gsi_evt_ring_err_cb\0".as_ptr()) as *const u8), (264 as i32));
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
_printk(((b"\x013ipa %s:%d Got GSI_EVT_UNSUPPORTED_INTER_EE_OP_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_eth_gsi_evt_ring_err_cb\0".as_ptr()) as *const u8), (267 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Got GSI_EVT_UNSUPPORTED_INTER_EE_OP_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_eth_gsi_evt_ring_err_cb\0".as_ptr()) as *const u8), (267 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Got GSI_EVT_UNSUPPORTED_INTER_EE_OP_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_eth_gsi_evt_ring_err_cb\0".as_ptr()) as *const u8), (267 as i32));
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
_printk(((b"\x013ipa %s:%d Got GSI_EVT_EVT_RING_EMPTY_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_eth_gsi_evt_ring_err_cb\0".as_ptr()) as *const u8), (270 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Got GSI_EVT_EVT_RING_EMPTY_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_eth_gsi_evt_ring_err_cb\0".as_ptr()) as *const u8), (270 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Got GSI_EVT_EVT_RING_EMPTY_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_eth_gsi_evt_ring_err_cb\0".as_ptr()) as *const u8), (270 as i32));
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
_printk(((b"\x013ipa %s:%d Unexpected err evt: %d\n\0".as_ptr()) as *const u8), ((b"ipa_eth_gsi_evt_ring_err_cb\0".as_ptr()) as *const u8), (273 as i32), (*(notify)).evt_id) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Unexpected err evt: %d\n\0".as_ptr()) as *const u8), ((b"ipa_eth_gsi_evt_ring_err_cb\0".as_ptr()) as *const u8), (273 as i32), (*(notify)).evt_id);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Unexpected err evt: %d\n\0".as_ptr()) as *const u8), ((b"ipa_eth_gsi_evt_ring_err_cb\0".as_ptr()) as *const u8), (273 as i32), (*(notify)).evt_id);
                        }
                    }
                }
            }
        },
    }
    ipa_assert();
}

// source line 278
unsafe extern "C" fn ipa_eth_gsi_chan_err_cb(mut notify: *mut gsi_chan_err_notify) {
    match (((*(notify)).evt_id) as i128) {
        0 => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x013ipa %s:%d Got GSI_CHAN_INVALID_TRE_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_eth_gsi_chan_err_cb\0".as_ptr()) as *const u8), (282 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Got GSI_CHAN_INVALID_TRE_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_eth_gsi_chan_err_cb\0".as_ptr()) as *const u8), (282 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Got GSI_CHAN_INVALID_TRE_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_eth_gsi_chan_err_cb\0".as_ptr()) as *const u8), (282 as i32));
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
_printk(((b"\x013ipa %s:%d Got GSI_CHAN_NON_ALLOCATED_EVT_ACCESS_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_eth_gsi_chan_err_cb\0".as_ptr()) as *const u8), (285 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Got GSI_CHAN_NON_ALLOCATED_EVT_ACCESS_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_eth_gsi_chan_err_cb\0".as_ptr()) as *const u8), (285 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Got GSI_CHAN_NON_ALLOCATED_EVT_ACCESS_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_eth_gsi_chan_err_cb\0".as_ptr()) as *const u8), (285 as i32));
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
_printk(((b"\x013ipa %s:%d Got GSI_CHAN_OUT_OF_BUFFERS_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_eth_gsi_chan_err_cb\0".as_ptr()) as *const u8), (288 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Got GSI_CHAN_OUT_OF_BUFFERS_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_eth_gsi_chan_err_cb\0".as_ptr()) as *const u8), (288 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Got GSI_CHAN_OUT_OF_BUFFERS_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_eth_gsi_chan_err_cb\0".as_ptr()) as *const u8), (288 as i32));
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
_printk(((b"\x013ipa %s:%d Got GSI_CHAN_OUT_OF_RESOURCES_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_eth_gsi_chan_err_cb\0".as_ptr()) as *const u8), (291 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Got GSI_CHAN_OUT_OF_RESOURCES_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_eth_gsi_chan_err_cb\0".as_ptr()) as *const u8), (291 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Got GSI_CHAN_OUT_OF_RESOURCES_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_eth_gsi_chan_err_cb\0".as_ptr()) as *const u8), (291 as i32));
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
_printk(((b"\x013ipa %s:%d Got GSI_CHAN_UNSUPPORTED_INTER_EE_OP_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_eth_gsi_chan_err_cb\0".as_ptr()) as *const u8), (294 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Got GSI_CHAN_UNSUPPORTED_INTER_EE_OP_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_eth_gsi_chan_err_cb\0".as_ptr()) as *const u8), (294 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Got GSI_CHAN_UNSUPPORTED_INTER_EE_OP_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_eth_gsi_chan_err_cb\0".as_ptr()) as *const u8), (294 as i32));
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
_printk(((b"\x013ipa %s:%d Got GSI_CHAN_HWO_1_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_eth_gsi_chan_err_cb\0".as_ptr()) as *const u8), (297 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Got GSI_CHAN_HWO_1_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_eth_gsi_chan_err_cb\0".as_ptr()) as *const u8), (297 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Got GSI_CHAN_HWO_1_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_eth_gsi_chan_err_cb\0".as_ptr()) as *const u8), (297 as i32));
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
_printk(((b"\x013ipa %s:%d Unexpected err evt: %d\n\0".as_ptr()) as *const u8), ((b"ipa_eth_gsi_chan_err_cb\0".as_ptr()) as *const u8), (300 as i32), (*(notify)).evt_id) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Unexpected err evt: %d\n\0".as_ptr()) as *const u8), ((b"ipa_eth_gsi_chan_err_cb\0".as_ptr()) as *const u8), (300 as i32), (*(notify)).evt_id);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Unexpected err evt: %d\n\0".as_ptr()) as *const u8), ((b"ipa_eth_gsi_chan_err_cb\0".as_ptr()) as *const u8), (300 as i32), (*(notify)).evt_id);
                        }
                    }
                }
            }
        },
    }
    ipa_assert();
}

// source line 306
unsafe extern "C" fn ipa_eth_setup_rtk_gsi_channel(mut pipe: *mut ipa_eth_client_pipe_info, mut ep: *mut ipa3_ep_context) -> i32 {
    let mut gsi_evt_ring_props: gsi_evt_ring_props = core::mem::zeroed::<gsi_evt_ring_props>();
    let mut gsi_channel_props: gsi_chan_props = core::mem::zeroed::<gsi_chan_props>();
    let mut ch_scratch: gsi_channel_scratch = core::mem::zeroed::<gsi_channel_scratch>();
    let mut evt_scratch: gsi_evt_scratch = core::mem::zeroed::<gsi_evt_scratch>();
    let mut gsi_ep_info: *const ipa_gsi_ep_config = (core::ptr::null_mut::<core::ffi::c_void>() as *const ipa_gsi_ep_config);
    let mut result: i32 = 0 as i32;
    let mut len: i32 = 0 as i32;
    let mut queue_number: i32 = 0 as i32;
    let mut bar_addr: u64 = 0 as u64;
    '__lbl_fail_get_gsi_ep_info: {
        '__lbl_fail_write_scratch: {
            if core::hint::unlikely((!(((*(pipe)).info).is_transfer_ring_valid))) {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d RTK transfer ring invalid\n\0".as_ptr()) as *const u8), ((b"ipa_eth_setup_rtk_gsi_channel\0".as_ptr()) as *const u8), (320 as i32)) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d RTK transfer ring invalid\n\0".as_ptr()) as *const u8), ((b"ipa_eth_setup_rtk_gsi_channel\0".as_ptr()) as *const u8), (320 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d RTK transfer ring invalid\n\0".as_ptr()) as *const u8), ((b"ipa_eth_setup_rtk_gsi_channel\0".as_ptr()) as *const u8), (320 as i32));
                            }
                        }
                    }
                }
                ipa_assert();
                return ((14 as i32)).wrapping_neg();
            }
            bar_addr = ((((((*(pipe)).info).client_info).rtk).bar_addr) | ((1099511627776 as u64)));
            memset((((((&raw mut (gsi_evt_ring_props))) as *mut gsi_evt_ring_props)) as *mut core::ffi::c_void), (0 as i32), (128u64));
            (gsi_evt_ring_props).intf = (((12 as i32)) as u32);
            (gsi_evt_ring_props).intr = (0 as u32);
            (gsi_evt_ring_props).re_size = (((32 as i32)) as u32);
            if (((*(pipe)).dir) == ((0 as u32))) {
                (gsi_evt_ring_props).int_modt = (((32 as i32)) as u16);
                (gsi_evt_ring_props).int_modc = (((128 as i32)) as u8);
            }
            (gsi_evt_ring_props).exclusive = ((1 as i32)) != 0;
            (gsi_evt_ring_props).err_cb = Some(ipa_eth_gsi_evt_ring_err_cb);
            (gsi_evt_ring_props).user_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
            (gsi_evt_ring_props).msi_addr = ((bar_addr).wrapping_add(((((*(pipe)).info).client_info).rtk).dest_tail_ptr_offs));
            len = ((((*(pipe)).info).transfer_ring_size) as i32);
            (gsi_evt_ring_props).ring_len = ((len) as u32);
            (gsi_evt_ring_props).ring_base_addr = ((*(pipe)).info).transfer_ring_base;
            result = gsi_alloc_evt_ring((((&raw mut (gsi_evt_ring_props))) as *mut gsi_evt_ring_props), (*(ipa3_ctx)).gsi_dev_hdl, (((&raw mut (*(ep)).gsi_evt_ring_hdl)) as *mut u64));
            if ((result) != ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d fail to alloc RX event ring\n\0".as_ptr()) as *const u8), ((b"ipa_eth_setup_rtk_gsi_channel\0".as_ptr()) as *const u8), (350 as i32)) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to alloc RX event ring\n\0".as_ptr()) as *const u8), ((b"ipa_eth_setup_rtk_gsi_channel\0".as_ptr()) as *const u8), (350 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to alloc RX event ring\n\0".as_ptr()) as *const u8), ((b"ipa_eth_setup_rtk_gsi_channel\0".as_ptr()) as *const u8), (350 as i32));
                            }
                        }
                    }
                }
                return ((14 as i32)).wrapping_neg();
            }
            ((*(ep)).gsi_mem_info).evt_ring_len = (gsi_evt_ring_props).ring_len;
            ((*(ep)).gsi_mem_info).evt_ring_base_addr = (gsi_evt_ring_props).ring_base_addr;
            memset((((((&raw mut (gsi_channel_props))) as *mut gsi_chan_props)) as *mut core::ffi::c_void), (0 as i32), (120u64));
            (gsi_channel_props).prot = (((12 as i32)) as u32);
            if (((*(pipe)).dir) == ((0 as u32))) {
                (gsi_channel_props).dir = (0 as u32);
            } else {
                (gsi_channel_props).dir = (((1 as i32)) as u32);
            }
            gsi_ep_info = ipa_get_gsi_ep_info((*(ep)).client);
            if (!(!(gsi_ep_info).is_null())) {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d Failed getting GSI EP info for client=%d\n\0".as_ptr()) as *const u8), ((b"ipa_eth_setup_rtk_gsi_channel\0".as_ptr()) as *const u8), (368 as i32), (*(ep)).client) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Failed getting GSI EP info for client=%d\n\0".as_ptr()) as *const u8), ((b"ipa_eth_setup_rtk_gsi_channel\0".as_ptr()) as *const u8), (368 as i32), (*(ep)).client);
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Failed getting GSI EP info for client=%d\n\0".as_ptr()) as *const u8), ((b"ipa_eth_setup_rtk_gsi_channel\0".as_ptr()) as *const u8), (368 as i32), (*(ep)).client);
                            }
                        }
                    }
                }
                result = ((22 as i32)).wrapping_neg();
                break '__lbl_fail_get_gsi_ep_info;
            } else {
                (gsi_channel_props).ch_id = (((*(gsi_ep_info)).ipa_gsi_chan_num) as u8);
            }
            (gsi_channel_props).evt_ring_hdl = (*(ep)).gsi_evt_ring_hdl;
            (gsi_channel_props).re_size = (((32 as i32)) as u32);
            (gsi_channel_props).use_db_eng = (((1 as i32)) as u32);
            (gsi_channel_props).db_in_bytes = (((1 as i32)) as u8);
            (gsi_channel_props).max_prefetch = (0 as u32);
            (gsi_channel_props).prefetch_mode = (*(gsi_ep_info)).prefetch_mode;
            (gsi_channel_props).empty_lvl_threshold = (*(gsi_ep_info)).prefetch_threshold;
            (gsi_channel_props).low_weight = (((1 as i32)) as u8);
            (gsi_channel_props).err_cb = Some(ipa_eth_gsi_chan_err_cb);
            (gsi_channel_props).ring_len = ((len) as u32);
            (gsi_channel_props).ring_base_addr = ((*(pipe)).info).transfer_ring_base;
            result = gsi_alloc_channel((((&raw mut (gsi_channel_props))) as *mut gsi_chan_props), (*(ipa3_ctx)).gsi_dev_hdl, (((&raw mut (*(ep)).gsi_chan_hdl)) as *mut u64));
            if ((result) != ((0 as i32))) {
                break '__lbl_fail_get_gsi_ep_info;
            }
            ((*(ep)).gsi_mem_info).chan_ring_len = (gsi_channel_props).ring_len;
            ((*(ep)).gsi_mem_info).chan_ring_base_addr = (gsi_channel_props).ring_base_addr;
            memset((((((&raw mut (evt_scratch))) as *mut gsi_evt_scratch)) as *mut core::ffi::c_void), (0 as i32), (8u64));
            queue_number = ((((((*(pipe)).info).client_info).rtk).queue_number) as i32);
            memset((((((&raw mut (ch_scratch))) as *mut gsi_channel_scratch)) as *mut core::ffi::c_void), (0 as i32), (24u64));
            core::ptr::write_unaligned(((&raw mut (*(((&raw mut (ch_scratch).rtk)) as *mut gsi_rtk_channel_scratch)).rtk_bar_low)) as *mut u32, ((bar_addr) as u32));
            gsi_rtk_channel_scratch::__bf_set_rtk_bar_high((((&raw mut (ch_scratch).rtk)) as *mut gsi_rtk_channel_scratch), ((((bar_addr) >> (((32 as i32)) as u32))) as u32));
            gsi_rtk_channel_scratch::__bf_set_queue_number((((&raw mut (ch_scratch).rtk)) as *mut gsi_rtk_channel_scratch), (((if (((*(pipe)).dir) == ((((1 as i32)) as u32))) { ((((((*(pipe)).info).client_info).rtk).queue_number) as i32) } else { (if ((queue_number) == ((0 as i32))) { (16 as i32) } else { (18 as i32) }) })) as u32));
            gsi_rtk_channel_scratch::__bf_set_fix_buff_size((((&raw mut (ch_scratch).rtk)) as *mut gsi_rtk_channel_scratch), ((__ilog2_u32(((*(pipe)).info).fix_buffer_size)) as u32));
            core::ptr::write_unaligned(((&raw mut (*(((&raw mut (ch_scratch).rtk)) as *mut gsi_rtk_channel_scratch)).rtk_buff_addr_low)) as *mut u32, ((((*(((*(pipe)).info).data_buff_list).wrapping_offset(((0 as i32)) as isize))).iova) as u32));
            gsi_rtk_channel_scratch::__bf_set_rtk_buff_addr_high((((&raw mut (ch_scratch).rtk)) as *mut gsi_rtk_channel_scratch), ((((((*(((*(pipe)).info).data_buff_list).wrapping_offset(((0 as i32)) as isize))).iova) >> (((32 as i32)) as u32))) as u32));
            result = gsi_write_channel_scratch((*(ep)).gsi_chan_hdl, ch_scratch);
            if ((result) != ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d failed to write evt ring scratch\n\0".as_ptr()) as *const u8), ((b"ipa_eth_setup_rtk_gsi_channel\0".as_ptr()) as *const u8), (426 as i32)) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to write evt ring scratch\n\0".as_ptr()) as *const u8), ((b"ipa_eth_setup_rtk_gsi_channel\0".as_ptr()) as *const u8), (426 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to write evt ring scratch\n\0".as_ptr()) as *const u8), ((b"ipa_eth_setup_rtk_gsi_channel\0".as_ptr()) as *const u8), (426 as i32));
                            }
                        }
                    }
                }
                break '__lbl_fail_write_scratch;
            }
            return (0 as i32);
        } // label: fail_write_scratch
        gsi_dealloc_channel((*(ep)).gsi_chan_hdl);
        (*(ep)).gsi_chan_hdl = (((!((0 as i32)))) as u64);
    } // label: fail_get_gsi_ep_info
    gsi_dealloc_evt_ring((*(ep)).gsi_evt_ring_hdl);
    (*(ep)).gsi_evt_ring_hdl = (((!((0 as i32)))) as u64);
    return result;
    0 as i32
}

// source line 439
unsafe extern "C" fn ipa_eth_get_smmu_domain(mut client_type: u32) -> *mut iommu_domain {
    if (((*(ipa3_ctx)).ipa_hw_type) < ((((21 as i32)) as u32))) {
        return ipa3_get_smmu_domain();
    }
    if ((((((((((((client_type) == ((((102 as i32)) as u32)))) || (((client_type) == ((((103 as i32)) as u32)))))) || (((client_type) == ((((108 as i32)) as u32)))))) || (((client_type) == ((((109 as i32)) as u32)))))) || (((client_type) == ((((48 as i32)) as u32)))))) || (((client_type) == ((((49 as i32)) as u32))))) {
        return ipa3_get_eth_smmu_domain();
    }
    if ((((client_type) == ((((116 as i32)) as u32)))) || (((client_type) == ((((117 as i32)) as u32))))) {
        return ipa3_get_eth1_smmu_domain();
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut iommu_domain);
}

// source line 452
unsafe extern "C" fn ipa_eth_is_smmu_buff_cb_bypass(mut client_type: u32) -> bool {
    if (((*(ipa3_ctx)).ipa_hw_type) < ((((21 as i32)) as u32))) {
        return (*((((&raw mut (*(ipa3_ctx)).s1_bypass_arr)) as *mut bool)).wrapping_offset(((0 as i32)) as isize));
    }
    if ((((((((((((client_type) == ((((102 as i32)) as u32)))) || (((client_type) == ((((103 as i32)) as u32)))))) || (((client_type) == ((((108 as i32)) as u32)))))) || (((client_type) == ((((109 as i32)) as u32)))))) || (((client_type) == ((((48 as i32)) as u32)))))) || (((client_type) == ((((49 as i32)) as u32))))) {
        return (*((((&raw mut (*(ipa3_ctx)).s1_bypass_arr)) as *mut bool)).wrapping_offset(((5 as i32)) as isize));
    }
    if ((((client_type) == ((((116 as i32)) as u32)))) || (((client_type) == ((((117 as i32)) as u32))))) {
        return (*((((&raw mut (*(ipa3_ctx)).s1_bypass_arr)) as *mut bool)).wrapping_offset(((6 as i32)) as isize));
    }
    return ((0 as i32)) != 0;
}

// source line 464
unsafe extern "C" fn ipa_eth_get_cb_type(mut client_type: u32) -> u32 {
    if ((((((((((((client_type) == ((((102 as i32)) as u32)))) || (((client_type) == ((((103 as i32)) as u32)))))) || (((client_type) == ((((108 as i32)) as u32)))))) || (((client_type) == ((((109 as i32)) as u32)))))) || (((client_type) == ((((48 as i32)) as u32)))))) || (((client_type) == ((((49 as i32)) as u32))))) {
        return (((5 as i32)) as u32);
    }
    if ((((client_type) == ((((116 as i32)) as u32)))) || (((client_type) == ((((117 as i32)) as u32))))) {
        return (((6 as i32)) as u32);
    }
    return (((7 as i32)) as u32);
}

// source line 475
unsafe extern "C" fn ipa3_smmu_map_eth_pipes(mut pipe: *mut ipa_eth_client_pipe_info, mut client_type: u32, mut map: bool) -> i32 {
    let mut smmu_domain: *mut iommu_domain = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iommu_domain);
    let mut result: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut iova: u64 = 0 as u64;
    let mut pa: u64 = 0 as u64;
    let mut iova_p: u64 = 0 as u64;
    let mut prev_iova_p: u64 = 0 as u64;
    let mut pa_p: u64 = 0 as u64;
    let mut size_p: u32 = 0 as u32;
    let mut cb_type: u32 = 0 as u32;
    let mut __x: u64 = 0 as u64;
    let mut __x__1: u64 = 0 as u64;
    let mut __y: u64 = 0 as u64;
    '__lbl_fail_map_buffer_smmu_enabled: {
        '__lbl_map_buffer: {
            result = ((22 as i32)).wrapping_neg();
            if ((((((*(pipe)).info).fix_buffer_size) as u64)) > ((4096 as u64))) {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d %s: invalid data buff size %d\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_eth_pipes\0".as_ptr()) as *const u8), (492 as i32), (if (((*(pipe)).dir) == ((0 as u32))) { ((b"TX\0".as_ptr()) as *mut u8) } else { ((b"RX\0".as_ptr()) as *mut u8) }), ((*(pipe)).info).fix_buffer_size) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d %s: invalid data buff size %d\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_eth_pipes\0".as_ptr()) as *const u8), (492 as i32), (if (((*(pipe)).dir) == ((0 as u32))) { ((b"TX\0".as_ptr()) as *mut u8) } else { ((b"RX\0".as_ptr()) as *mut u8) }), ((*(pipe)).info).fix_buffer_size);
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d %s: invalid data buff size %d\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_eth_pipes\0".as_ptr()) as *const u8), (492 as i32), (if (((*(pipe)).dir) == ((0 as u32))) { ((b"TX\0".as_ptr()) as *mut u8) } else { ((b"RX\0".as_ptr()) as *mut u8) }), ((*(pipe)).info).fix_buffer_size);
                            }
                        }
                    }
                }
                return ((22 as i32)).wrapping_neg();
            }
            if (*((((&raw mut (*(ipa3_ctx)).s1_bypass_arr)) as *mut bool)).wrapping_offset(((0 as i32)) as isize)) {
                {
                    (0 as i32);
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d AP SMMU is set to s1 bypass\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_eth_pipes\0".as_ptr()) as *const u8), (497 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d AP SMMU is set to s1 bypass\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_eth_pipes\0".as_ptr()) as *const u8), (497 as i32));
                            }
                        }
                    }
                }
                break '__lbl_map_buffer;
            }
            result = ipa3_smmu_map_peer_buff(((*(pipe)).info).transfer_ring_base, ((*(pipe)).info).transfer_ring_size, map, ((*(pipe)).info).transfer_ring_sgt, (0 as u32));
            if (result) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d failed to %s ring %d\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_eth_pipes\0".as_ptr()) as *const u8), (509 as i32), (if (((map) as i32)) != 0 { ((b"map\0".as_ptr()) as *mut u8) } else { ((b"unmap\0".as_ptr()) as *mut u8) }), result) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to %s ring %d\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_eth_pipes\0".as_ptr()) as *const u8), (509 as i32), (if (((map) as i32)) != 0 { ((b"map\0".as_ptr()) as *mut u8) } else { ((b"unmap\0".as_ptr()) as *mut u8) }), result);
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to %s ring %d\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_eth_pipes\0".as_ptr()) as *const u8), (509 as i32), (if (((map) as i32)) != 0 { ((b"map\0".as_ptr()) as *mut u8) } else { ((b"unmap\0".as_ptr()) as *mut u8) }), result);
                            }
                        }
                    }
                }
                return ((22 as i32)).wrapping_neg();
            }
        } // label: map_buffer
        if ipa_eth_is_smmu_buff_cb_bypass(client_type) {
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d SMMU cb for buffer is set to s1 bypass\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_eth_pipes\0".as_ptr()) as *const u8), (515 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d SMMU cb for buffer is set to s1 bypass\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_eth_pipes\0".as_ptr()) as *const u8), (515 as i32));
                        }
                    }
                }
            }
            return (0 as i32);
        }
        cb_type = ipa_eth_get_cb_type(client_type);
        if ((cb_type) >= ((((7 as i32)) as u32))) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d invalid CB type %d\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_eth_pipes\0".as_ptr()) as *const u8), (521 as i32), cb_type) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d invalid CB type %d\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_eth_pipes\0".as_ptr()) as *const u8), (521 as i32), cb_type);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d invalid CB type %d\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_eth_pipes\0".as_ptr()) as *const u8), (521 as i32), cb_type);
                        }
                    }
                }
            }
            break '__lbl_fail_map_buffer_smmu_enabled;
        }
        if (*(ipa3_get_smmu_ctx(cb_type))).shared {
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d SMMU cb %d is shared, no need to map buffers\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_eth_pipes\0".as_ptr()) as *const u8), (526 as i32), cb_type);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d SMMU cb %d is shared, no need to map buffers\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_eth_pipes\0".as_ptr()) as *const u8), (526 as i32), cb_type);
                        }
                    }
                }
            }
            return (0 as i32);
        } else {
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d SMMU cb %d is not shared, continue to map buffers\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_eth_pipes\0".as_ptr()) as *const u8), (530 as i32), cb_type);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d SMMU cb %d is not shared, continue to map buffers\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_eth_pipes\0".as_ptr()) as *const u8), (530 as i32), cb_type);
                        }
                    }
                }
            }
        }
        if ((*(pipe)).info).is_buffer_pool_valid {
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d buffer pool valid\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_eth_pipes\0".as_ptr()) as *const u8), (534 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d buffer pool valid\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_eth_pipes\0".as_ptr()) as *const u8), (534 as i32));
                        }
                    }
                }
            }
            result = ipa3_smmu_map_peer_buff(((*(pipe)).info).buffer_pool_base_addr, ((*(pipe)).info).fix_buffer_size, map, ((*(pipe)).info).buffer_pool_base_sgt, cb_type);
            if (result) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d failed to %s buffer %d cb_type %d\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_eth_pipes\0".as_ptr()) as *const u8), (543 as i32), (if (((map) as i32)) != 0 { ((b"map\0".as_ptr()) as *mut u8) } else { ((b"unmap\0".as_ptr()) as *mut u8) }), result, cb_type) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to %s buffer %d cb_type %d\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_eth_pipes\0".as_ptr()) as *const u8), (543 as i32), (if (((map) as i32)) != 0 { ((b"map\0".as_ptr()) as *mut u8) } else { ((b"unmap\0".as_ptr()) as *mut u8) }), result, cb_type);
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to %s buffer %d cb_type %d\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_eth_pipes\0".as_ptr()) as *const u8), (543 as i32), (if (((map) as i32)) != 0 { ((b"map\0".as_ptr()) as *mut u8) } else { ((b"unmap\0".as_ptr()) as *mut u8) }), result, cb_type);
                            }
                        }
                    }
                }
                break '__lbl_fail_map_buffer_smmu_enabled;
            }
        } else {
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d buffer pool not valid\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_eth_pipes\0".as_ptr()) as *const u8), (547 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d buffer pool not valid\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_eth_pipes\0".as_ptr()) as *const u8), (547 as i32));
                        }
                    }
                }
            }
            smmu_domain = ipa_eth_get_smmu_domain(client_type);
            if (!(!(smmu_domain).is_null())) {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d invalid smmu domain\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_eth_pipes\0".as_ptr()) as *const u8), (550 as i32)) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d invalid smmu domain\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_eth_pipes\0".as_ptr()) as *const u8), (550 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d invalid smmu domain\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_eth_pipes\0".as_ptr()) as *const u8), (550 as i32));
                            }
                        }
                    }
                }
                result = ((22 as i32)).wrapping_neg();
                break '__lbl_fail_map_buffer_smmu_enabled;
            }
            prev_iova_p = (0 as u64);
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < (((*(pipe)).info).data_buff_list_size))) { break '__kf_loop_1; }
                    iova = ((*(((*(pipe)).info).data_buff_list).wrapping_offset((i) as isize))).iova;
                    pa = ((*(((*(pipe)).info).data_buff_list).wrapping_offset((i) as isize))).pa;
                    {
                        iova_p = { let mut __x: u64 = iova;
((__x).wrapping_sub({ let __a: u64 = __x; let __b: u64 = (4096 as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b })) };
                        pa_p = { let mut __x__1: u64 = pa;
((__x__1).wrapping_sub({ let __a: u64 = __x__1; let __b: u64 = (4096 as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b })) };
                        size_p = (({ let mut __y: u64 = (4096 as u64);
(({ let __a: u64 = ((((((((((*(pipe)).info).fix_buffer_size) as u64)).wrapping_add(pa))).wrapping_sub(pa_p))).wrapping_add(((__y).wrapping_sub((((1 as i32)) as u64))))); let __b: u64 = __y; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(__y)) }) as u32);
                    }
                    if ((prev_iova_p) == (iova_p)) {
                        {
                            (0 as i32);
                            if !(ipa3_ctx).is_null() {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d current buffer and previous are on the same page, skip page mapping\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_eth_pipes\0".as_ptr()) as *const u8), (565 as i32));
                                }
                            }
                        }
                        continue '__kf_loop_1;
                    }
                    prev_iova_p = iova_p;
                    {
                        (0 as i32);
                        if !(ipa3_ctx).is_null() {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d %s 0x%llx to 0x%pa size %d\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_eth_pipes\0".as_ptr()) as *const u8), (570 as i32), (if (((map) as i32)) != 0 { ((b"mapping\0".as_ptr()) as *mut u8) } else { ((b"unmapping\0".as_ptr()) as *mut u8) }), iova_p, (((&raw mut (pa_p))) as *mut u64), size_p);
                            }
                        }
                    }
                    if map {
                        result = ipa3_iommu_map(smmu_domain, iova_p, pa_p, ((size_p) as u64), (3 as i32));
                        if (result) != 0 {
                            { {
}
_printk(((b"\x013ipa %s:%d Fail to map 0x%llx\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_eth_pipes\0".as_ptr()) as *const u8), (575 as i32), iova) };
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Fail to map 0x%llx\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_eth_pipes\0".as_ptr()) as *const u8), (575 as i32), iova);
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Fail to map 0x%llx\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_eth_pipes\0".as_ptr()) as *const u8), (575 as i32), iova);
                                    }
                                }
                            }
                        }
                    } else {
                        result = ((iommu_unmap(smmu_domain, iova_p, ((size_p) as u64))) as i32);
                        if ((((result) as u32)) != (size_p)) {
                            {
                                { {
}
_printk(((b"\x013ipa %s:%d Fail to unmap 0x%llx\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_eth_pipes\0".as_ptr()) as *const u8), (579 as i32), iova) };
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Fail to unmap 0x%llx\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_eth_pipes\0".as_ptr()) as *const u8), (579 as i32), iova);
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Fail to unmap 0x%llx\n\0".as_ptr()) as *const u8), ((b"ipa3_smmu_map_eth_pipes\0".as_ptr()) as *const u8), (579 as i32), iova);
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        return (0 as i32);
    } // label: fail_map_buffer_smmu_enabled
    ipa3_smmu_map_peer_buff(((*(pipe)).info).transfer_ring_base, ((*(pipe)).info).transfer_ring_size, (!(map)), ((*(pipe)).info).transfer_ring_sgt, (0 as u32));
    return result;
    0 as i32
}

// source line 597
unsafe extern "C" fn ipa_eth_setup_aqc_gsi_channel(mut pipe: *mut ipa_eth_client_pipe_info, mut ep: *mut ipa3_ep_context) -> i32 {
    let mut gsi_evt_ring_props: gsi_evt_ring_props = core::mem::zeroed::<gsi_evt_ring_props>();
    let mut gsi_channel_props: gsi_chan_props = core::mem::zeroed::<gsi_chan_props>();
    let mut ch_scratch: gsi_channel_scratch = core::mem::zeroed::<gsi_channel_scratch>();
    let mut evt_scratch: gsi_evt_scratch = core::mem::zeroed::<gsi_evt_scratch>();
    let mut gsi_ep_info: *const ipa_gsi_ep_config = (core::ptr::null_mut::<core::ffi::c_void>() as *const ipa_gsi_ep_config);
    let mut result: i32 = 0 as i32;
    let mut len: i32 = 0 as i32;
    let mut bar_addr: u64 = 0 as u64;
    let mut head_ptr: u64 = 0 as u64;
    '__lbl_fail_get_gsi_ep_info: {
        '__lbl_fail_write_scratch: {
            if core::hint::unlikely((!(((*(pipe)).info).is_transfer_ring_valid))) {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d RTK transfer ring invalid\n\0".as_ptr()) as *const u8), ((b"ipa_eth_setup_aqc_gsi_channel\0".as_ptr()) as *const u8), (611 as i32)) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d RTK transfer ring invalid\n\0".as_ptr()) as *const u8), ((b"ipa_eth_setup_aqc_gsi_channel\0".as_ptr()) as *const u8), (611 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d RTK transfer ring invalid\n\0".as_ptr()) as *const u8), ((b"ipa_eth_setup_aqc_gsi_channel\0".as_ptr()) as *const u8), (611 as i32));
                            }
                        }
                    }
                }
                ipa_assert();
                return ((14 as i32)).wrapping_neg();
            }
            bar_addr = ((((((*(pipe)).info).client_info).aqc).bar_addr) | ((1099511627776 as u64)));
            memset((((((&raw mut (gsi_evt_ring_props))) as *mut gsi_evt_ring_props)) as *mut core::ffi::c_void), (0 as i32), (128u64));
            (gsi_evt_ring_props).intf = (((8 as i32)) as u32);
            (gsi_evt_ring_props).intr = (0 as u32);
            (gsi_evt_ring_props).re_size = (((16 as i32)) as u32);
            (gsi_evt_ring_props).int_modt = (((32 as i32)) as u16);
            len = ((((*(pipe)).info).transfer_ring_size) as i32);
            (gsi_evt_ring_props).int_modc = (({ let __a: i32 = ((len).wrapping_mul((10 as i32))); let __b: i32 = (1600 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u8);
            (gsi_evt_ring_props).exclusive = ((1 as i32)) != 0;
            (gsi_evt_ring_props).err_cb = Some(ipa_eth_gsi_evt_ring_err_cb);
            (gsi_evt_ring_props).user_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
            (gsi_evt_ring_props).msi_addr = ((bar_addr).wrapping_add(((((*(pipe)).info).client_info).aqc).dest_tail_ptr_offs));
            (gsi_evt_ring_props).ring_len = ((len) as u32);
            (gsi_evt_ring_props).ring_base_addr = ((*(pipe)).info).transfer_ring_base;
            result = gsi_alloc_evt_ring((((&raw mut (gsi_evt_ring_props))) as *mut gsi_evt_ring_props), (*(ipa3_ctx)).gsi_dev_hdl, (((&raw mut (*(ep)).gsi_evt_ring_hdl)) as *mut u64));
            if ((result) != ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d fail to alloc RX event ring\n\0".as_ptr()) as *const u8), ((b"ipa_eth_setup_aqc_gsi_channel\0".as_ptr()) as *const u8), (640 as i32)) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to alloc RX event ring\n\0".as_ptr()) as *const u8), ((b"ipa_eth_setup_aqc_gsi_channel\0".as_ptr()) as *const u8), (640 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to alloc RX event ring\n\0".as_ptr()) as *const u8), ((b"ipa_eth_setup_aqc_gsi_channel\0".as_ptr()) as *const u8), (640 as i32));
                            }
                        }
                    }
                }
                result = ((14 as i32)).wrapping_neg();
            }
            ((*(ep)).gsi_mem_info).evt_ring_len = (gsi_evt_ring_props).ring_len;
            ((*(ep)).gsi_mem_info).evt_ring_base_addr = (gsi_evt_ring_props).ring_base_addr;
            memset((((((&raw mut (gsi_channel_props))) as *mut gsi_chan_props)) as *mut core::ffi::c_void), (0 as i32), (120u64));
            (gsi_channel_props).prot = (((8 as i32)) as u32);
            if (((*(pipe)).dir) == ((0 as u32))) {
                (gsi_channel_props).dir = (0 as u32);
            } else {
                (gsi_channel_props).dir = (((1 as i32)) as u32);
            }
            gsi_ep_info = ipa_get_gsi_ep_info((*(ep)).client);
            if (!(!(gsi_ep_info).is_null())) {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d Failed getting GSI EP info for client=%d\n\0".as_ptr()) as *const u8), ((b"ipa_eth_setup_aqc_gsi_channel\0".as_ptr()) as *const u8), (658 as i32), (*(ep)).client) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Failed getting GSI EP info for client=%d\n\0".as_ptr()) as *const u8), ((b"ipa_eth_setup_aqc_gsi_channel\0".as_ptr()) as *const u8), (658 as i32), (*(ep)).client);
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Failed getting GSI EP info for client=%d\n\0".as_ptr()) as *const u8), ((b"ipa_eth_setup_aqc_gsi_channel\0".as_ptr()) as *const u8), (658 as i32), (*(ep)).client);
                            }
                        }
                    }
                }
                result = ((22 as i32)).wrapping_neg();
                break '__lbl_fail_get_gsi_ep_info;
            } else {
                (gsi_channel_props).ch_id = (((*(gsi_ep_info)).ipa_gsi_chan_num) as u8);
            }
            (gsi_channel_props).evt_ring_hdl = (*(ep)).gsi_evt_ring_hdl;
            (gsi_channel_props).re_size = (((16 as i32)) as u32);
            (gsi_channel_props).use_db_eng = (((1 as i32)) as u32);
            (gsi_channel_props).db_in_bytes = (0 as u8);
            (gsi_channel_props).max_prefetch = (0 as u32);
            (gsi_channel_props).prefetch_mode = (*(gsi_ep_info)).prefetch_mode;
            (gsi_channel_props).empty_lvl_threshold = (*(gsi_ep_info)).prefetch_threshold;
            (gsi_channel_props).low_weight = (((1 as i32)) as u8);
            (gsi_channel_props).err_cb = Some(ipa_eth_gsi_chan_err_cb);
            (gsi_channel_props).ring_len = ((len) as u32);
            (gsi_channel_props).ring_base_addr = ((*(pipe)).info).transfer_ring_base;
            result = gsi_alloc_channel((((&raw mut (gsi_channel_props))) as *mut gsi_chan_props), (*(ipa3_ctx)).gsi_dev_hdl, (((&raw mut (*(ep)).gsi_chan_hdl)) as *mut u64));
            if ((result) != ((0 as i32))) {
                break '__lbl_fail_get_gsi_ep_info;
            }
            ((*(ep)).gsi_mem_info).chan_ring_len = (gsi_channel_props).ring_len;
            ((*(ep)).gsi_mem_info).chan_ring_base_addr = (gsi_channel_props).ring_base_addr;
            memset((((((&raw mut (evt_scratch))) as *mut gsi_evt_scratch)) as *mut core::ffi::c_void), (0 as i32), (8u64));
            if (((*(pipe)).dir) == ((0 as u32))) {
                core::ptr::write_unaligned(((&raw mut (*(((&raw mut (evt_scratch).aqc)) as *mut gsi_aqc_evt_scratch)).head_ptr_wrb_mod_threshold)) as *mut u8, (({ let __a: i32 = ((len).wrapping_mul((10 as i32))); let __b: i32 = (1600 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u8));
            }
            memset((((((&raw mut (ch_scratch))) as *mut gsi_channel_scratch)) as *mut core::ffi::c_void), (0 as i32), (24u64));
            gsi_aqc_channel_scratch::__bf_set_fix_buff_size((((&raw mut (ch_scratch).aqc)) as *mut gsi_aqc_channel_scratch), ((__ilog2_u32(((*(pipe)).info).fix_buffer_size)) as u32));
            head_ptr = ((((*(pipe)).info).client_info).aqc).head_ptr_offs;
            if (((*(pipe)).dir) == ((((1 as i32)) as u32))) {
                core::ptr::write_unaligned(((&raw mut (*(((&raw mut (ch_scratch).aqc)) as *mut gsi_aqc_channel_scratch)).buff_addr_lsb)) as *mut u32, ((((*(((*(pipe)).info).data_buff_list).wrapping_offset(((0 as i32)) as isize))).iova) as u32));
                gsi_aqc_channel_scratch::__bf_set_buff_addr_msb((((&raw mut (ch_scratch).aqc)) as *mut gsi_aqc_channel_scratch), ((((((*(((*(pipe)).info).data_buff_list).wrapping_offset(((0 as i32)) as isize))).iova) >> (((32 as i32)) as u32))) as u32));
                core::ptr::write_unaligned(((&raw mut (*(((&raw mut (ch_scratch).aqc)) as *mut gsi_aqc_channel_scratch)).head_ptr_lsb)) as *mut u32, ((((bar_addr).wrapping_add(head_ptr))) as u32));
                gsi_aqc_channel_scratch::__bf_set_head_ptr_msb((((&raw mut (ch_scratch).aqc)) as *mut gsi_aqc_channel_scratch), ((((((bar_addr).wrapping_add(head_ptr))) >> (((32 as i32)) as u32))) as u32));
            }
            result = gsi_write_channel_scratch((*(ep)).gsi_chan_hdl, ch_scratch);
            if ((result) != ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d failed to write evt ring scratch\n\0".as_ptr()) as *const u8), ((b"ipa_eth_setup_aqc_gsi_channel\0".as_ptr()) as *const u8), (710 as i32)) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to write evt ring scratch\n\0".as_ptr()) as *const u8), ((b"ipa_eth_setup_aqc_gsi_channel\0".as_ptr()) as *const u8), (710 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to write evt ring scratch\n\0".as_ptr()) as *const u8), ((b"ipa_eth_setup_aqc_gsi_channel\0".as_ptr()) as *const u8), (710 as i32));
                            }
                        }
                    }
                }
                break '__lbl_fail_write_scratch;
            }
            return (0 as i32);
        } // label: fail_write_scratch
        gsi_dealloc_channel((*(ep)).gsi_chan_hdl);
        (*(ep)).gsi_chan_hdl = (((!((0 as i32)))) as u64);
    } // label: fail_get_gsi_ep_info
    gsi_dealloc_evt_ring((*(ep)).gsi_evt_ring_hdl);
    (*(ep)).gsi_evt_ring_hdl = (((!((0 as i32)))) as u64);
    return result;
    0 as i32
}

// source line 723
unsafe extern "C" fn ipa_eth_setup_ntn_gsi_channel(mut pipe: *mut ipa_eth_client_pipe_info, mut ep: *mut ipa3_ep_context) -> i32 {
    let mut gsi_evt_ring_props: gsi_evt_ring_props = core::mem::zeroed::<gsi_evt_ring_props>();
    let mut gsi_channel_props: gsi_chan_props = core::mem::zeroed::<gsi_chan_props>();
    let mut ch_scratch: gsi_channel_scratch = core::mem::zeroed::<gsi_channel_scratch>();
    let mut evt_scratch: gsi_evt_scratch = core::mem::zeroed::<gsi_evt_scratch>();
    let mut gsi_ep_info: *const ipa_gsi_ep_config = (core::ptr::null_mut::<core::ffi::c_void>() as *const ipa_gsi_ep_config);
    let mut result: i32 = 0 as i32;
    let mut len: i32 = 0 as i32;
    let mut bar_addr: u64 = 0 as u64;
    '__lbl_fail_get_gsi_ep_info: {
        '__lbl_fail_write_scratch: {
            if core::hint::unlikely((!(((*(pipe)).info).is_transfer_ring_valid))) {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d NTN transfer ring invalid\n\0".as_ptr()) as *const u8), ((b"ipa_eth_setup_ntn_gsi_channel\0".as_ptr()) as *const u8), (736 as i32)) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d NTN transfer ring invalid\n\0".as_ptr()) as *const u8), ((b"ipa_eth_setup_ntn_gsi_channel\0".as_ptr()) as *const u8), (736 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d NTN transfer ring invalid\n\0".as_ptr()) as *const u8), ((b"ipa_eth_setup_ntn_gsi_channel\0".as_ptr()) as *const u8), (736 as i32));
                            }
                        }
                    }
                }
                ipa_assert();
                return ((14 as i32)).wrapping_neg();
            }
            bar_addr = (if ((((*((*(pipe)).client_info)).test) as i32)) != 0 { ((((*(pipe)).info).client_info).ntn).bar_addr } else { ((((((*(pipe)).info).client_info).ntn).bar_addr) | ((1099511627776 as u64))) });
            memset((((((&raw mut (gsi_evt_ring_props))) as *mut gsi_evt_ring_props)) as *mut core::ffi::c_void), (0 as i32), (128u64));
            (gsi_evt_ring_props).intf = (((13 as i32)) as u32);
            (gsi_evt_ring_props).re_size = (((16 as i32)) as u32);
            (gsi_evt_ring_props).intr = (0 as u32);
            (gsi_evt_ring_props).int_modt = (((32 as i32)) as u16);
            len = ((((*(pipe)).info).transfer_ring_size) as i32);
            (gsi_evt_ring_props).int_modc = (({ let __a: i32 = ((len).wrapping_mul((10 as i32))); let __b: i32 = (1600 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u8);
            (gsi_evt_ring_props).exclusive = ((1 as i32)) != 0;
            (gsi_evt_ring_props).err_cb = Some(ipa_eth_gsi_evt_ring_err_cb);
            (gsi_evt_ring_props).user_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
            (gsi_evt_ring_props).msi_addr = ((bar_addr).wrapping_add(((((*(pipe)).info).client_info).ntn).tail_ptr_offs));
            (gsi_evt_ring_props).ring_len = ((len) as u32);
            (gsi_evt_ring_props).ring_base_addr = ((*(pipe)).info).transfer_ring_base;
            result = gsi_alloc_evt_ring((((&raw mut (gsi_evt_ring_props))) as *mut gsi_evt_ring_props), (*(ipa3_ctx)).gsi_dev_hdl, (((&raw mut (*(ep)).gsi_evt_ring_hdl)) as *mut u64));
            if ((result) != ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d fail to alloc RX event ring\n\0".as_ptr()) as *const u8), ((b"ipa_eth_setup_ntn_gsi_channel\0".as_ptr()) as *const u8), (770 as i32)) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to alloc RX event ring\n\0".as_ptr()) as *const u8), ((b"ipa_eth_setup_ntn_gsi_channel\0".as_ptr()) as *const u8), (770 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to alloc RX event ring\n\0".as_ptr()) as *const u8), ((b"ipa_eth_setup_ntn_gsi_channel\0".as_ptr()) as *const u8), (770 as i32));
                            }
                        }
                    }
                }
                result = ((14 as i32)).wrapping_neg();
            }
            ((*(ep)).gsi_mem_info).evt_ring_len = (gsi_evt_ring_props).ring_len;
            ((*(ep)).gsi_mem_info).evt_ring_base_addr = (gsi_evt_ring_props).ring_base_addr;
            memset((((((&raw mut (gsi_channel_props))) as *mut gsi_chan_props)) as *mut core::ffi::c_void), (0 as i32), (120u64));
            (gsi_channel_props).prot = (((13 as i32)) as u32);
            if (((*(pipe)).dir) == ((0 as u32))) {
                (gsi_channel_props).dir = (0 as u32);
            } else {
                (gsi_channel_props).dir = (((1 as i32)) as u32);
            }
            gsi_ep_info = ipa_get_gsi_ep_info((*(ep)).client);
            if (!(!(gsi_ep_info).is_null())) {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d Failed getting GSI EP info for client=%d\n\0".as_ptr()) as *const u8), ((b"ipa_eth_setup_ntn_gsi_channel\0".as_ptr()) as *const u8), (789 as i32), (*(ep)).client) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Failed getting GSI EP info for client=%d\n\0".as_ptr()) as *const u8), ((b"ipa_eth_setup_ntn_gsi_channel\0".as_ptr()) as *const u8), (789 as i32), (*(ep)).client);
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Failed getting GSI EP info for client=%d\n\0".as_ptr()) as *const u8), ((b"ipa_eth_setup_ntn_gsi_channel\0".as_ptr()) as *const u8), (789 as i32), (*(ep)).client);
                            }
                        }
                    }
                }
                result = ((22 as i32)).wrapping_neg();
                break '__lbl_fail_get_gsi_ep_info;
            } else {
                (gsi_channel_props).ch_id = (((*(gsi_ep_info)).ipa_gsi_chan_num) as u8);
            }
            (gsi_channel_props).evt_ring_hdl = (*(ep)).gsi_evt_ring_hdl;
            (gsi_channel_props).re_size = (((16 as i32)) as u32);
            (gsi_channel_props).use_db_eng = (((1 as i32)) as u32);
            (gsi_channel_props).db_in_bytes = (((1 as i32)) as u8);
            (gsi_channel_props).max_prefetch = (0 as u32);
            (gsi_channel_props).prefetch_mode = (*(gsi_ep_info)).prefetch_mode;
            (gsi_channel_props).empty_lvl_threshold = (*(gsi_ep_info)).prefetch_threshold;
            (gsi_channel_props).low_weight = (((1 as i32)) as u8);
            (gsi_channel_props).err_cb = Some(ipa_eth_gsi_chan_err_cb);
            (gsi_channel_props).ring_len = ((len) as u32);
            (gsi_channel_props).ring_base_addr = ((*(pipe)).info).transfer_ring_base;
            result = gsi_alloc_channel((((&raw mut (gsi_channel_props))) as *mut gsi_chan_props), (*(ipa3_ctx)).gsi_dev_hdl, (((&raw mut (*(ep)).gsi_chan_hdl)) as *mut u64));
            if ((result) != ((0 as i32))) {
                break '__lbl_fail_get_gsi_ep_info;
            }
            ((*(ep)).gsi_mem_info).chan_ring_len = (gsi_channel_props).ring_len;
            ((*(ep)).gsi_mem_info).chan_ring_base_addr = (gsi_channel_props).ring_base_addr;
            memset((((((&raw mut (evt_scratch))) as *mut gsi_evt_scratch)) as *mut core::ffi::c_void), (0 as i32), (8u64));
            memset((((((&raw mut (ch_scratch))) as *mut gsi_channel_scratch)) as *mut core::ffi::c_void), (0 as i32), (24u64));
            gsi_ntn_channel_scratch::__bf_set_fix_buff_size((((&raw mut (ch_scratch).ntn)) as *mut gsi_ntn_channel_scratch), ((__ilog2_u32(((*(pipe)).info).fix_buffer_size)) as u32));
            if ((*(pipe)).info).is_buffer_pool_valid {
                core::ptr::write_unaligned(((&raw mut (*(((&raw mut (ch_scratch).ntn)) as *mut gsi_ntn_channel_scratch)).buff_addr_lsb)) as *mut u32, ((((*(pipe)).info).buffer_pool_base_addr) as u32));
                gsi_ntn_channel_scratch::__bf_set_buff_addr_msb((((&raw mut (ch_scratch).ntn)) as *mut gsi_ntn_channel_scratch), ((((((*(pipe)).info).buffer_pool_base_addr) >> (((32 as i32)) as u32))) as u32));
            } else {
                core::ptr::write_unaligned(((&raw mut (*(((&raw mut (ch_scratch).ntn)) as *mut gsi_ntn_channel_scratch)).buff_addr_lsb)) as *mut u32, ((((*(((*(pipe)).info).data_buff_list).wrapping_offset(((0 as i32)) as isize))).iova) as u32));
                gsi_ntn_channel_scratch::__bf_set_buff_addr_msb((((&raw mut (ch_scratch).ntn)) as *mut gsi_ntn_channel_scratch), ((((((*(((*(pipe)).info).data_buff_list).wrapping_offset(((0 as i32)) as isize))).iova) >> (((32 as i32)) as u32))) as u32));
            }
            if (((*(pipe)).dir) == ((0 as u32))) {
                if (((((((((*(pipe)).info).client_info).ntn).ioc_mod_threshold) as i32)) != 0) && (((((((((*(pipe)).info).client_info).ntn).ioc_mod_threshold) as i32)) < ({ let __a: i32 = len; let __b: i32 = (16 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b })))) {
                    gsi_ntn_channel_scratch::__bf_set_ioc_mod_threshold((((&raw mut (ch_scratch).ntn)) as *mut gsi_ntn_channel_scratch), ((((((*(pipe)).info).client_info).ntn).ioc_mod_threshold) as u32));
                } else {
                    gsi_ntn_channel_scratch::__bf_set_ioc_mod_threshold((((&raw mut (ch_scratch).ntn)) as *mut gsi_ntn_channel_scratch), (((32 as i32)) as u32));
                }
            }
            result = gsi_write_channel_scratch((*(ep)).gsi_chan_hdl, ch_scratch);
            if ((result) != ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d failed to write evt ring scratch\n\0".as_ptr()) as *const u8), ((b"ipa_eth_setup_ntn_gsi_channel\0".as_ptr()) as *const u8), (849 as i32)) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to write evt ring scratch\n\0".as_ptr()) as *const u8), ((b"ipa_eth_setup_ntn_gsi_channel\0".as_ptr()) as *const u8), (849 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to write evt ring scratch\n\0".as_ptr()) as *const u8), ((b"ipa_eth_setup_ntn_gsi_channel\0".as_ptr()) as *const u8), (849 as i32));
                            }
                        }
                    }
                }
                break '__lbl_fail_write_scratch;
            }
            return (0 as i32);
        } // label: fail_write_scratch
        gsi_dealloc_channel((*(ep)).gsi_chan_hdl);
        (*(ep)).gsi_chan_hdl = (((!((0 as i32)))) as u64);
    } // label: fail_get_gsi_ep_info
    gsi_dealloc_evt_ring((*(ep)).gsi_evt_ring_hdl);
    (*(ep)).gsi_evt_ring_hdl = (((!((0 as i32)))) as u64);
    return result;
    0 as i32
}

// source line 862
unsafe extern "C" fn ipa3_eth_get_prot(mut pipe: *mut ipa_eth_client_pipe_info, mut prot: *mut u32) -> i32 {
    let mut ret: i32 = (0 as i32);
    match (((*((*(pipe)).client_info)).client_type) as i128) {
        0 | 1 => '__kf_sw_1: {
            (*(prot)) = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        2 | 3 => '__kf_sw_1: {
            (*(prot)) = (((9 as i32)) as u32);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            (*(prot)) = (((10 as i32)) as u32);
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            (*(prot)) = (((5 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x013ipa %s:%d invalid client type%d\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_get_prot\0".as_ptr()) as *const u8), (887 as i32), (*((*(pipe)).client_info)).client_type) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d invalid client type%d\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_get_prot\0".as_ptr()) as *const u8), (887 as i32), (*((*(pipe)).client_info)).client_type);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d invalid client type%d\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_get_prot\0".as_ptr()) as *const u8), (887 as i32), (*((*(pipe)).client_info)).client_type);
                        }
                    }
                }
            }
            (*(prot)) = (((11 as i32)) as u32);
            ret = ((14 as i32)).wrapping_neg();
        },
    }
    return ret;
}

// source line 895
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_eth_connect(mut pipe: *mut ipa_eth_client_pipe_info, mut client_type: u32) -> i32 {
    let mut ep: *mut ipa3_ep_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_ep_context);
    let mut ep_idx: i32 = 0 as i32;
    let mut vlan_mode: bool = false;
    let mut result: i32 = 0 as i32;
    let mut gsi_db_addr_low: u32 = 0 as u32;
    let mut gsi_db_addr_high: u32 = 0 as u32;
    let mut db_addr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut evt_ring_db_addr_low: u32 = 0 as u32;
    let mut evt_ring_db_addr_high: u32 = 0 as u32;
    let mut db_val: u32 = 0 as u32;
    let mut id: i32 = 0 as i32;
    let mut ch: i32 = 0 as i32;
    let mut bar_addr: u64 = 0 as u64;
    let mut prot: u32 = 0 as u32;
    let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut r#type: u32 = 0 as u32;
    let mut inst_id: u8 = 0 as u8;
    let mut eth_info: *mut ipa3_eth_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_eth_info);
    let mut log_info__1: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut log_info__2: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    '__lbl_disable_data_path_fail: {
        '__lbl_cfg_ep_fail: {
            '__lbl_setup_gsi_ch_fail: {
                '__lbl_query_ch_db_fail: {
                    '__lbl_query_msi_fail: {
                        '__lbl_ioremap_fail: {
                            '__lbl_enable_data_path_fail: {
                                '__lbl_start_channel_fail: {
                                    '__lbl_uc_init_peripheral_fail: {
                                        '__lbl_config_uc_fail: {
                                            result = (0 as i32);
                                            db_val = (0 as u32);
                                            ep_idx = ipa_get_ep_mapping(client_type);
                                            if ((((ep_idx) == (((1 as i32)).wrapping_neg()))) || (((ep_idx) >= ((31 as i32))))) {
                                                {
                                                    { {
}
_printk(((b"\x013ipa %s:%d undefined client_type\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_connect\0".as_ptr()) as *const u8), (916 as i32)) };
                                                    if !(ipa3_ctx).is_null() {
                                                        {
                                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d undefined client_type\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_connect\0".as_ptr()) as *const u8), (916 as i32));
                                                            }
                                                        }
                                                        {
                                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d undefined client_type\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_connect\0".as_ptr()) as *const u8), (916 as i32));
                                                            }
                                                        }
                                                    }
                                                }
                                                return ((14 as i32)).wrapping_neg();
                                            }
                                            if (!(((*(pipe)).info).is_transfer_ring_valid)) {
                                                {
                                                    { {
}
_printk(((b"\x013ipa %s:%d transfer ring not valid!\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_connect\0".as_ptr()) as *const u8), (922 as i32)) };
                                                    if !(ipa3_ctx).is_null() {
                                                        {
                                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d transfer ring not valid!\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_connect\0".as_ptr()) as *const u8), (922 as i32));
                                                            }
                                                        }
                                                        {
                                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d transfer ring not valid!\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_connect\0".as_ptr()) as *const u8), (922 as i32));
                                                            }
                                                        }
                                                    }
                                                }
                                                return ((22 as i32)).wrapping_neg();
                                            }
                                            if (((*((*(pipe)).client_info)).client_type) == ((((4 as i32)) as u32))) {
                                                if ((((*(pipe)).info).fix_buffer_size) != ((((2048 as i32)) as u32))) {
                                                    {
                                                        { {
}
_printk(((b"\x013ipa %s:%d fix buffer size %u not valid for NTN, use 2K\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_connect\0".as_ptr()) as *const u8), (929 as i32), ((*(pipe)).info).fix_buffer_size) };
                                                        if !(ipa3_ctx).is_null() {
                                                            {
                                                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fix buffer size %u not valid for NTN, use 2K\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_connect\0".as_ptr()) as *const u8), (929 as i32), ((*(pipe)).info).fix_buffer_size);
                                                                }
                                                            }
                                                            {
                                                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fix buffer size %u not valid for NTN, use 2K\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_connect\0".as_ptr()) as *const u8), (929 as i32), ((*(pipe)).info).fix_buffer_size);
                                                                }
                                                            }
                                                        }
                                                    }
                                                    return ((22 as i32)).wrapping_neg();
                                                }
                                            }
                                            result = ipa_is_vlan_mode((0 as u32), (((&raw mut (vlan_mode))) as *mut bool));
                                            if (result) != 0 {
                                                {
                                                    { {
}
_printk(((b"\x013ipa %s:%d Could not determine IPA VLAN mode\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_connect\0".as_ptr()) as *const u8), (960 as i32)) };
                                                    if !(ipa3_ctx).is_null() {
                                                        {
                                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Could not determine IPA VLAN mode\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_connect\0".as_ptr()) as *const u8), (960 as i32));
                                                            }
                                                        }
                                                        {
                                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Could not determine IPA VLAN mode\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_connect\0".as_ptr()) as *const u8), (960 as i32));
                                                            }
                                                        }
                                                    }
                                                }
                                                return result;
                                            }
                                            result = ipa3_eth_get_prot(pipe, (((&raw mut (prot))) as *mut u32));
                                            if (result) != 0 {
                                                {
                                                    { {
}
_printk(((b"\x013ipa %s:%d Could not determine protocol\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_connect\0".as_ptr()) as *const u8), (967 as i32)) };
                                                    if !(ipa3_ctx).is_null() {
                                                        {
                                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Could not determine protocol\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_connect\0".as_ptr()) as *const u8), (967 as i32));
                                                            }
                                                        }
                                                        {
                                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Could not determine protocol\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_connect\0".as_ptr()) as *const u8), (967 as i32));
                                                            }
                                                        }
                                                    }
                                                }
                                                return result;
                                            }
                                            result = ipa3_smmu_map_eth_pipes(pipe, client_type, ((1 as i32)) != 0);
                                            if (result) != 0 {
                                                {
                                                    { {
}
_printk(((b"\x013ipa %s:%d failed to map SMMU %d\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_connect\0".as_ptr()) as *const u8), (973 as i32), result) };
                                                    if !(ipa3_ctx).is_null() {
                                                        {
                                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to map SMMU %d\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_connect\0".as_ptr()) as *const u8), (973 as i32), result);
                                                            }
                                                        }
                                                        {
                                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to map SMMU %d\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_connect\0".as_ptr()) as *const u8), (973 as i32), result);
                                                            }
                                                        }
                                                    }
                                                }
                                                return result;
                                            }
                                            ep = (((((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ep_idx) as isize))) as *mut ipa3_ep_context);
                                            memset(((ep) as *mut core::ffi::c_void), (0 as i32), (472 as u64));
                                            {
                                                (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_eth_i.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_eth_i.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_eth_i.c\0".as_ptr()) as *mut u8) });
                                                (log_info).line = (979 as i32);
                                                (log_info).r#type = (((1 as i32)) as u32);
                                                (log_info).id_string = ((b"ipa3_eth_connect\0".as_ptr()) as *const u8);
                                                ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
                                            }
                                            (*(ep)).valid = (1 as i32);
                                            (*(ep)).client = client_type;
                                            result = ipa3_disable_data_path(((ep_idx) as u32));
                                            if (result) != 0 {
                                                {
                                                    { {
}
_printk(((b"\x013ipa %s:%d disable data path failed res=%d clnt=%d.\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_connect\0".as_ptr()) as *const u8), (985 as i32), result, ep_idx) };
                                                    if !(ipa3_ctx).is_null() {
                                                        {
                                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d disable data path failed res=%d clnt=%d.\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_connect\0".as_ptr()) as *const u8), (985 as i32), result, ep_idx);
                                                            }
                                                        }
                                                        {
                                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d disable data path failed res=%d clnt=%d.\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_connect\0".as_ptr()) as *const u8), (985 as i32), result, ep_idx);
                                                            }
                                                        }
                                                    }
                                                }
                                                break '__lbl_disable_data_path_fail;
                                            }
                                            (((*(ep)).cfg).nat).nat_en = (((if ((((client_type) < ((((134 as i32)) as u32)))) && (((((client_type) & ((((1 as i32)) as u32)))) == ((0 as u32))))) { (1 as i32) } else { (0 as i32) })) as u32);
                                            (((*(ep)).cfg).hdr).hdr_len = (((if (((vlan_mode) as i32)) != 0 { (18 as i32) } else { (14 as i32) })) as u32);
                                            (((*(ep)).cfg).mode).mode = (0 as u32);
                                            if ((((client_type) < ((((134 as i32)) as u32)))) && (((((client_type) & ((((1 as i32)) as u32)))) == ((((1 as i32)) as u32))))) {
                                                (((*(ep)).cfg).aggr).aggr_en = (((1 as i32)) as u32);
                                                (((*(ep)).cfg).aggr).aggr = (((4 as i32)) as u32);
                                                (((*(ep)).cfg).aggr).aggr_byte_limit = (((2 as i32)) as u32);
                                                (((*(ep)).cfg).aggr).aggr_pkt_limit = (((1 as i32)) as u32);
                                                (((*(ep)).cfg).aggr).aggr_hard_byte_limit_en = (((1 as i32)) as u32);
                                            } else {
                                                (*(ep)).client_notify = ((*(pipe)).info).notify;
                                                (*(ep)).r#priv = ((*(pipe)).info).r#priv;
                                                if vlan_mode {
                                                    (((*(ep)).cfg).hdr).hdr_ofst_metadata_valid = (((1 as i32)) as u32);
                                                    (((*(ep)).cfg).hdr).hdr_ofst_metadata = (((14 as i32)) as u32);
                                                    (((*(ep)).cfg).hdr).hdr_metadata_reg_valid = (0 as u32);
                                                }
                                            }
                                            if (ipa3_cfg_ep(((ep_idx) as u32), (((((&raw mut (*(ep)).cfg)) as *mut ipa_ep_cfg)) as *const ipa_ep_cfg))) != 0 {
                                                {
                                                    { {
}
_printk(((b"\x013ipa %s:%d fail to setup rx pipe cfg\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_connect\0".as_ptr()) as *const u8), (1010 as i32)) };
                                                    if !(ipa3_ctx).is_null() {
                                                        {
                                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to setup rx pipe cfg\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_connect\0".as_ptr()) as *const u8), (1010 as i32));
                                                            }
                                                        }
                                                        {
                                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to setup rx pipe cfg\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_connect\0".as_ptr()) as *const u8), (1010 as i32));
                                                            }
                                                        }
                                                    }
                                                }
                                                break '__lbl_cfg_ep_fail;
                                            }
                                            if ((((client_type) < ((((134 as i32)) as u32)))) && (((((client_type) & ((((1 as i32)) as u32)))) == ((0 as u32))))) {
                                                ipa3_install_dflt_flt_rules(((ep_idx) as u32));
                                            }
                                            {
                                                (0 as i32);
                                                if !(ipa3_ctx).is_null() {
                                                    {
                                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d client %d (ep: %d) connected\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_connect\0".as_ptr()) as *const u8), (1016 as i32), client_type, ep_idx);
                                                        }
                                                    }
                                                    {
                                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d client %d (ep: %d) connected\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_connect\0".as_ptr()) as *const u8), (1016 as i32), client_type, ep_idx);
                                                        }
                                                    }
                                                }
                                            }
                                            match ((prot) as i128) {
                                                9 => '__kf_sw_1: {
                                                    result = ipa_eth_setup_rtk_gsi_channel(pipe, ep);
                                                    break '__kf_sw_1;
                                                },
                                                1 => '__kf_sw_1: {
                                                    result = ipa_eth_setup_aqc_gsi_channel(pipe, ep);
                                                    break '__kf_sw_1;
                                                },
                                                10 => '__kf_sw_1: {
                                                    result = ipa_eth_setup_ntn_gsi_channel(pipe, ep);
                                                    break '__kf_sw_1;
                                                },
                                                _ => '__kf_sw_1: {
                                                    {
                                                        { {
}
_printk(((b"\x013ipa %s:%d unknown protocol %d\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_connect\0".as_ptr()) as *const u8), (1029 as i32), prot) };
                                                        if !(ipa3_ctx).is_null() {
                                                            {
                                                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d unknown protocol %d\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_connect\0".as_ptr()) as *const u8), (1029 as i32), prot);
                                                                }
                                                            }
                                                            {
                                                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d unknown protocol %d\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_connect\0".as_ptr()) as *const u8), (1029 as i32), prot);
                                                                }
                                                            }
                                                        }
                                                    }
                                                    result = ((22 as i32)).wrapping_neg();
                                                },
                                            }
                                            if (result) != 0 {
                                                {
                                                    { {
}
_printk(((b"\x013ipa %s:%d fail to setup eth gsi rx channel\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_connect\0".as_ptr()) as *const u8), (1033 as i32)) };
                                                    if !(ipa3_ctx).is_null() {
                                                        {
                                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to setup eth gsi rx channel\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_connect\0".as_ptr()) as *const u8), (1033 as i32));
                                                            }
                                                        }
                                                        {
                                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to setup eth gsi rx channel\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_connect\0".as_ptr()) as *const u8), (1033 as i32));
                                                            }
                                                        }
                                                    }
                                                }
                                                result = ((14 as i32)).wrapping_neg();
                                                break '__lbl_setup_gsi_ch_fail;
                                            }
                                            if (gsi_query_channel_db_addr((*(ep)).gsi_chan_hdl, (((&raw mut (gsi_db_addr_low))) as *mut u32), (((&raw mut (gsi_db_addr_high))) as *mut u32))) != 0 {
                                                {
                                                    { {
}
_printk(((b"\x013ipa %s:%d failed to query gsi rx db addr\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_connect\0".as_ptr()) as *const u8), (1040 as i32)) };
                                                    if !(ipa3_ctx).is_null() {
                                                        {
                                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to query gsi rx db addr\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_connect\0".as_ptr()) as *const u8), (1040 as i32));
                                                            }
                                                        }
                                                        {
                                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to query gsi rx db addr\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_connect\0".as_ptr()) as *const u8), (1040 as i32));
                                                            }
                                                        }
                                                    }
                                                }
                                                result = ((14 as i32)).wrapping_neg();
                                                break '__lbl_query_ch_db_fail;
                                            }
                                            if (((*(ipa3_ctx)).ipa_hw_type) >= ((((21 as i32)) as u32))) {
                                                match ((prot) as i128) {
                                                    1 => '__kf_sw_2: {
                                                        if ((((client_type) < ((((134 as i32)) as u32)))) && (((((client_type) & ((((1 as i32)) as u32)))) == ((0 as u32))))) {
                                                            if (gsi_query_msi_addr((*(ep)).gsi_chan_hdl, (((&raw mut ((*(pipe)).info).db_pa)) as *mut u64))) != 0 {
                                                                result = ((14 as i32)).wrapping_neg();
                                                                break '__lbl_query_msi_fail;
                                                            }
                                                        } else {
                                                            ((*(pipe)).info).db_pa = ((gsi_db_addr_low) as u64);
                                                            ((*(pipe)).info).db_val = (0 as u32);
                                                            db_addr = __ioremap_prot(((gsi_db_addr_low) as u64), (((4 as i32)) as u64), { let mut __init: pgprot_t = core::mem::zeroed();
__init.pgprot = (((((((((((((((3 as u64)) | ((if (((arm64_use_ng_mappings) as i32)) != 0 { (2048 as u64) } else { (0 as u64) })))) | ((768 as u64)))) | ((1024 as u64)))) | ((9007199254740992 as u64)))) | ((18014398509481984 as u64)))) | ((2251799813685248 as u64)))) | ((16 as u64)));
__init });
                                                            if (!(!(db_addr).is_null())) {
                                                                {
                                                                    { {
}
_printk(((b"\x013ipa %s:%d ioremap failed\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_connect\0".as_ptr()) as *const u8), (1060 as i32)) };
                                                                    if !(ipa3_ctx).is_null() {
                                                                        {
                                                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ioremap failed\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_connect\0".as_ptr()) as *const u8), (1060 as i32));
                                                                            }
                                                                        }
                                                                        {
                                                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ioremap failed\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_connect\0".as_ptr()) as *const u8), (1060 as i32));
                                                                            }
                                                                        }
                                                                    }
                                                                }
                                                                result = ((14 as i32)).wrapping_neg();
                                                                break '__lbl_ioremap_fail;
                                                            }
                                                            db_val = ((((*(ep)).gsi_mem_info).chan_ring_base_addr) as u32);
                                                            { let __old = db_val; let __nv = __old.wrapping_add(((*(ep)).gsi_mem_info).chan_ring_len); db_val = __nv; __nv };
                                                            iowrite32(db_val, ((db_addr) as *mut core::ffi::c_void));
                                                            iounmap(((db_addr) as *mut core::ffi::c_void));
                                                        }
                                                        break '__kf_sw_2;
                                                    },
                                                    9 => '__kf_sw_2: {
                                                        if (gsi_query_msi_addr((*(ep)).gsi_chan_hdl, (((&raw mut ((*(pipe)).info).db_pa)) as *mut u64))) != 0 {
                                                            result = ((14 as i32)).wrapping_neg();
                                                            break '__lbl_query_msi_fail;
                                                        }
                                                        if ((((client_type) < ((((134 as i32)) as u32)))) && (((((client_type) & ((((1 as i32)) as u32)))) == ((((1 as i32)) as u32))))) {
                                                            db_addr = __ioremap_prot(((*(pipe)).info).db_pa, (((4 as i32)) as u64), { let mut __init: pgprot_t = core::mem::zeroed();
__init.pgprot = (((((((((((((((3 as u64)) | ((if (((arm64_use_ng_mappings) as i32)) != 0 { (2048 as u64) } else { (0 as u64) })))) | ((768 as u64)))) | ((1024 as u64)))) | ((9007199254740992 as u64)))) | ((18014398509481984 as u64)))) | ((2251799813685248 as u64)))) | ((16 as u64)));
__init });
                                                            if (!(!(db_addr).is_null())) {
                                                                {
                                                                    { {
}
_printk(((b"\x013ipa %s:%d ioremap failed\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_connect\0".as_ptr()) as *const u8), (1081 as i32)) };
                                                                    if !(ipa3_ctx).is_null() {
                                                                        {
                                                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ioremap failed\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_connect\0".as_ptr()) as *const u8), (1081 as i32));
                                                                            }
                                                                        }
                                                                        {
                                                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ioremap failed\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_connect\0".as_ptr()) as *const u8), (1081 as i32));
                                                                            }
                                                                        }
                                                                    }
                                                                }
                                                                result = ((14 as i32)).wrapping_neg();
                                                                break '__lbl_ioremap_fail;
                                                            }
                                                            db_val = (((4059 as i32)) as u32);
                                                            iowrite32(db_val, ((db_addr) as *mut core::ffi::c_void));
                                                            iounmap(((db_addr) as *mut core::ffi::c_void));
                                                        }
                                                        break '__kf_sw_2;
                                                    },
                                                    10 => '__kf_sw_2: {
                                                        if (gsi_query_msi_addr((*(ep)).gsi_chan_hdl, (((&raw mut ((*(pipe)).info).db_pa)) as *mut u64))) != 0 {
                                                            result = ((14 as i32)).wrapping_neg();
                                                            break '__lbl_query_msi_fail;
                                                        }
                                                        ((*(pipe)).info).db_val = (0 as u32);
                                                        if ((((client_type) < ((((134 as i32)) as u32)))) && (((((client_type) & ((((1 as i32)) as u32)))) == ((((1 as i32)) as u32))))) {
                                                            db_addr = __ioremap_prot(((*(pipe)).info).db_pa, (((4 as i32)) as u64), { let mut __init: pgprot_t = core::mem::zeroed();
__init.pgprot = (((((((((((((((3 as u64)) | ((if (((arm64_use_ng_mappings) as i32)) != 0 { (2048 as u64) } else { (0 as u64) })))) | ((768 as u64)))) | ((1024 as u64)))) | ((9007199254740992 as u64)))) | ((18014398509481984 as u64)))) | ((2251799813685248 as u64)))) | ((16 as u64)));
__init });
                                                            if (!(!(db_addr).is_null())) {
                                                                {
                                                                    { {
}
_printk(((b"\x013ipa %s:%d ioremap failed\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_connect\0".as_ptr()) as *const u8), (1101 as i32)) };
                                                                    if !(ipa3_ctx).is_null() {
                                                                        {
                                                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ioremap failed\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_connect\0".as_ptr()) as *const u8), (1101 as i32));
                                                                            }
                                                                        }
                                                                        {
                                                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ioremap failed\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_connect\0".as_ptr()) as *const u8), (1101 as i32));
                                                                            }
                                                                        }
                                                                    }
                                                                }
                                                                result = ((14 as i32)).wrapping_neg();
                                                                break '__lbl_ioremap_fail;
                                                            }
                                                            iowrite32(db_val, ((db_addr) as *mut core::ffi::c_void));
                                                            iounmap(((db_addr) as *mut core::ffi::c_void));
                                                        }
                                                        break '__kf_sw_2;
                                                    },
                                                    _ => '__kf_sw_2: {
                                                        {
                                                            { {
}
_printk(((b"\x013ipa %s:%d unknown protocol %d\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_connect\0".as_ptr()) as *const u8), (1112 as i32), prot) };
                                                            if !(ipa3_ctx).is_null() {
                                                                {
                                                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d unknown protocol %d\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_connect\0".as_ptr()) as *const u8), (1112 as i32), prot);
                                                                    }
                                                                }
                                                                {
                                                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d unknown protocol %d\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_connect\0".as_ptr()) as *const u8), (1112 as i32), prot);
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    },
                                                }
                                            } else {
                                                if ((((client_type) < ((((134 as i32)) as u32)))) && (((((client_type) & ((((1 as i32)) as u32)))) == ((0 as u32))))) {
                                                    if ((prot) == ((((9 as i32)) as u32))) {
                                                        ((*(pipe)).info).db_pa = (((((((*(ipa3_ctx)).ipa_wrapper_base).wrapping_add(ipahal_get_reg_base()))).wrapping_add(ipahal_get_reg_mn_ofst((((66 as i32)) as u32), (((1 as i32)) as u32), (((20 as i32)) as u32))))) as u64);
                                                        ((*(pipe)).info).db_val = (((1 as i32)) as u32);
                                                    } else {
                                                        if ((prot) == ((((1 as i32)) as u32))) {
                                                            ((*(pipe)).info).db_pa = (((((((*(ipa3_ctx)).ipa_wrapper_base).wrapping_add(ipahal_get_reg_base()))).wrapping_add(ipahal_get_reg_mn_ofst((((66 as i32)) as u32), (((1 as i32)) as u32), (0 as u32))))) as u64);
                                                            ((*(pipe)).info).db_val = (((1668246893 as i32)) as u32);
                                                        }
                                                    }
                                                    db_addr = __ioremap_prot(((gsi_db_addr_low) as u64), (((4 as i32)) as u64), { let mut __init: pgprot_t = core::mem::zeroed();
__init.pgprot = (((((((((((((((3 as u64)) | ((if (((arm64_use_ng_mappings) as i32)) != 0 { (2048 as u64) } else { (0 as u64) })))) | ((768 as u64)))) | ((1024 as u64)))) | ((9007199254740992 as u64)))) | ((18014398509481984 as u64)))) | ((2251799813685248 as u64)))) | ((16 as u64)));
__init });
                                                    if (!(!(db_addr).is_null())) {
                                                        {
                                                            { {
}
_printk(((b"\x013ipa %s:%d ioremap failed\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_connect\0".as_ptr()) as *const u8), (1135 as i32)) };
                                                            if !(ipa3_ctx).is_null() {
                                                                {
                                                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ioremap failed\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_connect\0".as_ptr()) as *const u8), (1135 as i32));
                                                                    }
                                                                }
                                                                {
                                                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ioremap failed\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_connect\0".as_ptr()) as *const u8), (1135 as i32));
                                                                    }
                                                                }
                                                            }
                                                        }
                                                        result = ((14 as i32)).wrapping_neg();
                                                        break '__lbl_ioremap_fail;
                                                    }
                                                    db_val = ((((*(ep)).gsi_mem_info).chan_ring_base_addr) as u32);
                                                    iowrite32(db_val, ((db_addr) as *mut core::ffi::c_void));
                                                    iounmap(((db_addr) as *mut core::ffi::c_void));
                                                } else {
                                                    if ((prot) == ((((9 as i32)) as u32))) {
                                                        ((*(pipe)).info).db_pa = (((((((*(ipa3_ctx)).ipa_wrapper_base).wrapping_add(ipahal_get_reg_base()))).wrapping_add(ipahal_get_reg_mn_ofst((((66 as i32)) as u32), (((1 as i32)) as u32), (((21 as i32)) as u32))))) as u64);
                                                        ((*(pipe)).info).db_val = (((2 as i32)) as u32);
                                                    } else {
                                                        if ((prot) == ((((1 as i32)) as u32))) {
                                                            ((*(pipe)).info).db_pa = ((gsi_db_addr_low) as u64);
                                                            ((*(pipe)).info).db_val = (0 as u32);
                                                        }
                                                    }
                                                    db_addr = __ioremap_prot(((gsi_db_addr_low) as u64), (((4 as i32)) as u64), { let mut __init: pgprot_t = core::mem::zeroed();
__init.pgprot = (((((((((((((((3 as u64)) | ((if (((arm64_use_ng_mappings) as i32)) != 0 { (2048 as u64) } else { (0 as u64) })))) | ((768 as u64)))) | ((1024 as u64)))) | ((9007199254740992 as u64)))) | ((18014398509481984 as u64)))) | ((2251799813685248 as u64)))) | ((16 as u64)));
__init });
                                                    if (!(!(db_addr).is_null())) {
                                                        {
                                                            { {
}
_printk(((b"\x013ipa %s:%d ioremap failed\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_connect\0".as_ptr()) as *const u8), (1159 as i32)) };
                                                            if !(ipa3_ctx).is_null() {
                                                                {
                                                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ioremap failed\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_connect\0".as_ptr()) as *const u8), (1159 as i32));
                                                                    }
                                                                }
                                                                {
                                                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ioremap failed\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_connect\0".as_ptr()) as *const u8), (1159 as i32));
                                                                    }
                                                                }
                                                            }
                                                        }
                                                        result = ((14 as i32)).wrapping_neg();
                                                        break '__lbl_ioremap_fail;
                                                    }
                                                    db_val = ((((*(ep)).gsi_mem_info).chan_ring_base_addr) as u32);
                                                    { let __old = db_val; let __nv = __old.wrapping_add(((*(ep)).gsi_mem_info).chan_ring_len); db_val = __nv; __nv };
                                                    iowrite32(db_val, ((db_addr) as *mut core::ffi::c_void));
                                                    iounmap(((db_addr) as *mut core::ffi::c_void));
                                                }
                                            }
                                            gsi_query_evt_ring_db_addr((*(ep)).gsi_evt_ring_hdl, (((&raw mut (evt_ring_db_addr_low))) as *mut u32), (((&raw mut (evt_ring_db_addr_high))) as *mut u32));
                                            {
                                                (0 as i32);
                                                if !(ipa3_ctx).is_null() {
                                                    {
                                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d evt_ring_hdl %lu, db_addr_low %u db_addr_high %u\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_connect\0".as_ptr()) as *const u8), (1174 as i32), (*(ep)).gsi_evt_ring_hdl, evt_ring_db_addr_low, evt_ring_db_addr_high);
                                                        }
                                                    }
                                                    {
                                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d evt_ring_hdl %lu, db_addr_low %u db_addr_high %u\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_connect\0".as_ptr()) as *const u8), (1174 as i32), (*(ep)).gsi_evt_ring_hdl, evt_ring_db_addr_low, evt_ring_db_addr_high);
                                                        }
                                                    }
                                                }
                                            }
                                            db_addr = __ioremap_prot(((evt_ring_db_addr_low) as u64), (((4 as i32)) as u64), { let mut __init: pgprot_t = core::mem::zeroed();
__init.pgprot = (((((((((((((((3 as u64)) | ((if (((arm64_use_ng_mappings) as i32)) != 0 { (2048 as u64) } else { (0 as u64) })))) | ((768 as u64)))) | ((1024 as u64)))) | ((9007199254740992 as u64)))) | ((18014398509481984 as u64)))) | ((2251799813685248 as u64)))) | ((16 as u64)));
__init });
                                            if (!(!(db_addr).is_null())) {
                                                {
                                                    { {
}
_printk(((b"\x013ipa %s:%d ioremap failed\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_connect\0".as_ptr()) as *const u8), (1178 as i32)) };
                                                    if !(ipa3_ctx).is_null() {
                                                        {
                                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ioremap failed\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_connect\0".as_ptr()) as *const u8), (1178 as i32));
                                                            }
                                                        }
                                                        {
                                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ioremap failed\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_connect\0".as_ptr()) as *const u8), (1178 as i32));
                                                            }
                                                        }
                                                    }
                                                }
                                                result = ((14 as i32)).wrapping_neg();
                                                break '__lbl_ioremap_fail;
                                            }
                                            db_val = ((((*(ep)).gsi_mem_info).evt_ring_base_addr) as u32);
                                            { let __old = db_val; let __nv = __old.wrapping_add(((*(ep)).gsi_mem_info).evt_ring_len); db_val = __nv; __nv };
                                            if (((((*(ipa3_ctx)).ipa_hw_type) >= ((((21 as i32)) as u32)))) && (((prot) == ((((9 as i32)) as u32))))) {
                                                { let __old = db_val; let __nv = __old.wrapping_add((((32 as i32)) as u32)); db_val = __nv; __nv };
                                            } else {
                                                { let __old = db_val; let __nv = __old.wrapping_add((((16 as i32)) as u32)); db_val = __nv; __nv };
                                            }
                                            iowrite32(db_val, ((db_addr) as *mut core::ffi::c_void));
                                            iounmap(((db_addr) as *mut core::ffi::c_void));
                                            result = ipa3_enable_data_path(((ep_idx) as u32));
                                            if (result) != 0 {
                                                {
                                                    { {
}
_printk(((b"\x013ipa %s:%d enable data path failed res=%d clnt=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_connect\0".as_ptr()) as *const u8), (1205 as i32), result, ep_idx) };
                                                    if !(ipa3_ctx).is_null() {
                                                        {
                                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d enable data path failed res=%d clnt=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_connect\0".as_ptr()) as *const u8), (1205 as i32), result, ep_idx);
                                                            }
                                                        }
                                                        {
                                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d enable data path failed res=%d clnt=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_connect\0".as_ptr()) as *const u8), (1205 as i32), result, ep_idx);
                                                            }
                                                        }
                                                    }
                                                }
                                                break '__lbl_enable_data_path_fail;
                                            }
                                            result = gsi_start_channel((*(ep)).gsi_chan_hdl);
                                            if (result) != 0 {
                                                {
                                                    { {
}
_printk(((b"\x013ipa %s:%d failed to start gsi tx channel\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_connect\0".as_ptr()) as *const u8), (1212 as i32)) };
                                                    if !(ipa3_ctx).is_null() {
                                                        {
                                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to start gsi tx channel\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_connect\0".as_ptr()) as *const u8), (1212 as i32));
                                                            }
                                                        }
                                                        {
                                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to start gsi tx channel\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_connect\0".as_ptr()) as *const u8), (1212 as i32));
                                                            }
                                                        }
                                                    }
                                                }
                                                break '__lbl_start_channel_fail;
                                            }
                                            id = (if (((*(pipe)).dir) == ((0 as u32))) { (1 as i32) } else { (0 as i32) });
                                            if (((((*(ipa3_ctx)).ipa_hw_type) >= ((((17 as i32)) as u32)))) && ((((*(ipa3_ctx)).ipa_hw_type) != ((((23 as i32)) as u32))))) {
                                                core::ptr::write_unaligned(((&raw mut ((*((((&raw mut ((*((((&raw mut (*(ipa3_ctx)).gsi_info)) as *mut IpaHwOffloadStatsAllocCmdData_t)).wrapping_offset((prot) as isize))).ch_id_info)) as *mut IpaOffloadStatschannel_info)).wrapping_offset((id) as isize))).ch_id)) as *mut u8, (((*(ep)).gsi_chan_hdl) as u8));
                                                core::ptr::write_unaligned(((&raw mut ((*((((&raw mut ((*((((&raw mut (*(ipa3_ctx)).gsi_info)) as *mut IpaHwOffloadStatsAllocCmdData_t)).wrapping_offset((prot) as isize))).ch_id_info)) as *mut IpaOffloadStatschannel_info)).wrapping_offset((id) as isize))).dir)) as *mut u8, (((*(pipe)).dir) as u8));
                                                ipa3_uc_debug_stats_alloc((*((((&raw mut (*(ipa3_ctx)).gsi_info)) as *mut IpaHwOffloadStatsAllocCmdData_t)).wrapping_offset((prot) as isize)));
                                            }
                                            ch = (0 as i32);
                                            if (((((*(ipa3_ctx)).ipa_hw_type) == ((((17 as i32)) as u32)))) && (((prot) == ((((1 as i32)) as u32))))) {
                                                r#type = (*((*(pipe)).client_info)).client_type;
                                                inst_id = (*((*(pipe)).client_info)).inst_id;
                                                eth_info = (((((((((((&raw mut (*(ipa3_ctx)).eth_info)) as *mut [ipa3_eth_info; 2])).wrapping_offset((r#type) as isize))) as *mut ipa3_eth_info)).wrapping_offset((inst_id) as isize))) as *mut ipa3_eth_info);
                                                if (!(((*(eth_info)).num_ch) != 0)) {
                                                    bar_addr = ((((((*(pipe)).info).client_info).aqc).bar_addr) | ((1099511627776 as u64)));
                                                    result = ipa3_eth_uc_init_peripheral(((1 as i32)) != 0, (((1 as i32)) as u8), bar_addr);
                                                    if (result) != 0 {
                                                        {
                                                            { {
}
_printk(((b"\x013ipa %s:%d failed to init peripheral from uc\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_connect\0".as_ptr()) as *const u8), (1244 as i32)) };
                                                            if !(ipa3_ctx).is_null() {
                                                                {
                                                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to init peripheral from uc\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_connect\0".as_ptr()) as *const u8), (1244 as i32));
                                                                    }
                                                                }
                                                                {
                                                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to init peripheral from uc\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_connect\0".as_ptr()) as *const u8), (1244 as i32));
                                                                    }
                                                                }
                                                            }
                                                        }
                                                        break '__lbl_uc_init_peripheral_fail;
                                                    }
                                                }
                                                ch = ((((((*(pipe)).info).client_info).aqc).aqc_ch) as i32);
                                            }
                                            ipa3_eth_save_client_mapping(pipe, client_type, id, ep_idx, (((*(ep)).gsi_chan_hdl) as i32));
                                            if (((((*(ipa3_ctx)).ipa_hw_type) == ((((17 as i32)) as u32)))) || (((prot) == ((((9 as i32)) as u32))))) {
                                                result = ipa3_eth_config_uc(((1 as i32)) != 0, ((prot) as u8), (((if (((*(pipe)).dir) == ((0 as u32))) { (1 as i32) } else { (0 as i32) })) as u8), (((*(ep)).gsi_chan_hdl) as u8), ((ch) as u8));
                                                if (result) != 0 {
                                                    {
                                                        { {
}
_printk(((b"\x013ipa %s:%d failed to config uc\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_connect\0".as_ptr()) as *const u8), (1261 as i32)) };
                                                        if !(ipa3_ctx).is_null() {
                                                            {
                                                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to config uc\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_connect\0".as_ptr()) as *const u8), (1261 as i32));
                                                                }
                                                            }
                                                            {
                                                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to config uc\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_connect\0".as_ptr()) as *const u8), (1261 as i32));
                                                                }
                                                            }
                                                        }
                                                    }
                                                    break '__lbl_config_uc_fail;
                                                }
                                            }
                                            {
                                                (log_info__1).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_eth_i.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_eth_i.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_eth_i.c\0".as_ptr()) as *mut u8) });
                                                (log_info__1).line = (1266 as i32);
                                                (log_info__1).r#type = (((1 as i32)) as u32);
                                                (log_info__1).id_string = ((b"ipa3_eth_connect\0".as_ptr()) as *const u8);
                                                ipa3_dec_client_disable_clks((((&raw mut (log_info__1))) as *mut ipa_active_client_logging_info));
                                            }
                                            return (0 as i32);
                                        } // label: config_uc_fail
                                        if (((((*(ipa3_ctx)).ipa_hw_type) >= ((((17 as i32)) as u32)))) && ((((*(ipa3_ctx)).ipa_hw_type) != ((((23 as i32)) as u32))))) {
                                            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut ((*((((&raw mut (*(ipa3_ctx)).gsi_info)) as *mut IpaHwOffloadStatsAllocCmdData_t)).wrapping_offset((prot) as isize))).ch_id_info)) as *mut IpaOffloadStatschannel_info)).wrapping_offset((id) as isize))).ch_id)) as *mut u8, (((255 as i32)) as u8));
                                            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut ((*((((&raw mut (*(ipa3_ctx)).gsi_info)) as *mut IpaHwOffloadStatsAllocCmdData_t)).wrapping_offset((prot) as isize))).ch_id_info)) as *mut IpaOffloadStatschannel_info)).wrapping_offset((id) as isize))).dir)) as *mut u8, (((*(pipe)).dir) as u8));
                                            ipa3_uc_debug_stats_alloc((*((((&raw mut (*(ipa3_ctx)).gsi_info)) as *mut IpaHwOffloadStatsAllocCmdData_t)).wrapping_offset((prot) as isize)));
                                        }
                                    } // label: uc_init_peripheral_fail
                                    ipa_stop_gsi_channel((((*(ep)).gsi_chan_hdl) as u32));
                                } // label: start_channel_fail
                                ipa3_disable_data_path(((ep_idx) as u32));
                            } // label: enable_data_path_fail
                        } // label: ioremap_fail
                    } // label: query_msi_fail
                } // label: query_ch_db_fail
            } // label: setup_gsi_ch_fail
        } // label: cfg_ep_fail
    } // label: disable_data_path_fail
    ipa3_smmu_map_eth_pipes(pipe, client_type, ((0 as i32)) != 0);
    {
        (log_info__2).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_eth_i.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_eth_i.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_eth_i.c\0".as_ptr()) as *mut u8) });
        (log_info__2).line = (1291 as i32);
        (log_info__2).r#type = (((1 as i32)) as u32);
        (log_info__2).id_string = ((b"ipa3_eth_connect\0".as_ptr()) as *const u8);
        ipa3_dec_client_disable_clks((((&raw mut (log_info__2))) as *mut ipa_active_client_logging_info));
    }
    return result;
    0 as i32
}

// source line 1296
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_eth_disconnect(mut pipe: *mut ipa_eth_client_pipe_info, mut client_type: u32) -> i32 {
    let mut result: i32 = 0 as i32;
    let mut ep: *mut ipa3_ep_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_ep_context);
    let mut ep_idx: i32 = 0 as i32;
    let mut id: i32 = 0 as i32;
    let mut prot: u32 = 0 as u32;
    let mut log_info: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut log_info__1: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut log_info__2: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    let mut r#type: u32 = 0 as u32;
    let mut inst_id: u8 = 0 as u8;
    let mut eth_info: *mut ipa3_eth_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_eth_info);
    let mut log_info__3: ipa_active_client_logging_info = core::mem::zeroed::<ipa_active_client_logging_info>();
    '__lbl_fail: {
        result = (0 as i32);
        result = ipa3_eth_get_prot(pipe, (((&raw mut (prot))) as *mut u32));
        if (result) != 0 {
            {
                { {
}
_printk(((b"\x013ipa %s:%d Could not determine protocol\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_disconnect\0".as_ptr()) as *const u8), (1308 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Could not determine protocol\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_disconnect\0".as_ptr()) as *const u8), (1308 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Could not determine protocol\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_disconnect\0".as_ptr()) as *const u8), (1308 as i32));
                        }
                    }
                }
            }
            return result;
        }
        {
            (log_info).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_eth_i.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_eth_i.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_eth_i.c\0".as_ptr()) as *mut u8) });
            (log_info).line = (1312 as i32);
            (log_info).r#type = (((1 as i32)) as u32);
            (log_info).id_string = ((b"ipa3_eth_disconnect\0".as_ptr()) as *const u8);
            ipa3_inc_client_enable_clks((((&raw mut (log_info))) as *mut ipa_active_client_logging_info));
        }
        ep_idx = ipa_get_ep_mapping(client_type);
        if ((((ep_idx) == (((1 as i32)).wrapping_neg()))) || (((ep_idx) >= ((31 as i32))))) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d undefined client_type\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_disconnect\0".as_ptr()) as *const u8), (1315 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d undefined client_type\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_disconnect\0".as_ptr()) as *const u8), (1315 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d undefined client_type\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_disconnect\0".as_ptr()) as *const u8), (1315 as i32));
                        }
                    }
                }
            }
            {
                (log_info__1).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_eth_i.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_eth_i.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_eth_i.c\0".as_ptr()) as *mut u8) });
                (log_info__1).line = (1316 as i32);
                (log_info__1).r#type = (((1 as i32)) as u32);
                (log_info__1).id_string = ((b"ipa3_eth_disconnect\0".as_ptr()) as *const u8);
                ipa3_dec_client_disable_clks((((&raw mut (log_info__1))) as *mut ipa_active_client_logging_info));
            }
            return ((14 as i32)).wrapping_neg();
        }
        ep = (((((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ep_idx) as isize))) as *mut ipa3_ep_context);
        result = ipa3_disable_data_path(((ep_idx) as u32));
        if (result) != 0 {
            {
                { {
}
_printk(((b"\x013ipa %s:%d enable data path failed res=%d clnt=%d.\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_disconnect\0".as_ptr()) as *const u8), (1324 as i32), result, ep_idx) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d enable data path failed res=%d clnt=%d.\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_disconnect\0".as_ptr()) as *const u8), (1324 as i32), result, ep_idx);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d enable data path failed res=%d clnt=%d.\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_disconnect\0".as_ptr()) as *const u8), (1324 as i32), result, ep_idx);
                        }
                    }
                }
            }
            {
                (log_info__2).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_eth_i.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_eth_i.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_eth_i.c\0".as_ptr()) as *mut u8) });
                (log_info__2).line = (1325 as i32);
                (log_info__2).r#type = (((1 as i32)) as u32);
                (log_info__2).id_string = ((b"ipa3_eth_disconnect\0".as_ptr()) as *const u8);
                ipa3_dec_client_disable_clks((((&raw mut (log_info__2))) as *mut ipa_active_client_logging_info));
            }
            return ((14 as i32)).wrapping_neg();
        }
        id = (if (((*(pipe)).dir) == ((0 as u32))) { (1 as i32) } else { (0 as i32) });
        if (((((*(ipa3_ctx)).ipa_hw_type) >= ((((17 as i32)) as u32)))) && ((((*(ipa3_ctx)).ipa_hw_type) != ((((23 as i32)) as u32))))) {
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut ((*((((&raw mut (*(ipa3_ctx)).gsi_info)) as *mut IpaHwOffloadStatsAllocCmdData_t)).wrapping_offset((prot) as isize))).ch_id_info)) as *mut IpaOffloadStatschannel_info)).wrapping_offset((id) as isize))).ch_id)) as *mut u8, (((255 as i32)) as u8));
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut ((*((((&raw mut (*(ipa3_ctx)).gsi_info)) as *mut IpaHwOffloadStatsAllocCmdData_t)).wrapping_offset((prot) as isize))).ch_id_info)) as *mut IpaOffloadStatschannel_info)).wrapping_offset((id) as isize))).dir)) as *mut u8, (((*(pipe)).dir) as u8));
            ipa3_uc_debug_stats_alloc((*((((&raw mut (*(ipa3_ctx)).gsi_info)) as *mut IpaHwOffloadStatsAllocCmdData_t)).wrapping_offset((prot) as isize)));
        }
        result = ipa_stop_gsi_channel(((ep_idx) as u32));
        if (result) != 0 {
            {
                { {
}
_printk(((b"\x013ipa %s:%d failed to stop gsi channel %d\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_disconnect\0".as_ptr()) as *const u8), (1342 as i32), ep_idx) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to stop gsi channel %d\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_disconnect\0".as_ptr()) as *const u8), (1342 as i32), ep_idx);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to stop gsi channel %d\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_disconnect\0".as_ptr()) as *const u8), (1342 as i32), ep_idx);
                        }
                    }
                }
            }
            result = ((14 as i32)).wrapping_neg();
            ipa_assert();
            break '__lbl_fail;
        }
        if (((((*(ipa3_ctx)).ipa_hw_type) == ((((17 as i32)) as u32)))) || (((prot) == ((((9 as i32)) as u32))))) {
            result = ipa3_eth_config_uc(((0 as i32)) != 0, ((prot) as u8), (((if (((*(pipe)).dir) == ((0 as u32))) { (1 as i32) } else { (0 as i32) })) as u8), (((*(ep)).gsi_chan_hdl) as u8), (0 as u8));
            if (result) != 0 {
                { {
}
_printk(((b"\x013ipa %s:%d failed to config uc\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_disconnect\0".as_ptr()) as *const u8), (1356 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to config uc\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_disconnect\0".as_ptr()) as *const u8), (1356 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to config uc\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_disconnect\0".as_ptr()) as *const u8), (1356 as i32));
                        }
                    }
                }
            }
        }
        result = ipa3_reset_gsi_channel(((ep_idx) as u32));
        if ((result) != ((0 as i32))) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d failed to reset gsi channel: %d.\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_disconnect\0".as_ptr()) as *const u8), (1362 as i32), result) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to reset gsi channel: %d.\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_disconnect\0".as_ptr()) as *const u8), (1362 as i32), result);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to reset gsi channel: %d.\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_disconnect\0".as_ptr()) as *const u8), (1362 as i32), result);
                        }
                    }
                }
            }
            ipa_assert();
            break '__lbl_fail;
        }
        result = gsi_reset_evt_ring((*(ep)).gsi_evt_ring_hdl);
        if ((result) != ((0 as i32))) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d failed to reset evt ring: %d.\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_disconnect\0".as_ptr()) as *const u8), (1368 as i32), result) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to reset evt ring: %d.\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_disconnect\0".as_ptr()) as *const u8), (1368 as i32), result);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to reset evt ring: %d.\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_disconnect\0".as_ptr()) as *const u8), (1368 as i32), result);
                        }
                    }
                }
            }
            ipa_assert();
            break '__lbl_fail;
        }
        result = ipa3_release_gsi_channel(((ep_idx) as u32));
        if (result) != 0 {
            {
                { {
}
_printk(((b"\x013ipa %s:%d failed to release gsi channel: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_disconnect\0".as_ptr()) as *const u8), (1374 as i32), result) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to release gsi channel: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_disconnect\0".as_ptr()) as *const u8), (1374 as i32), result);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to release gsi channel: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_disconnect\0".as_ptr()) as *const u8), (1374 as i32), result);
                        }
                    }
                }
            }
            ipa_assert();
            break '__lbl_fail;
        }
        memset(((ep) as *mut core::ffi::c_void), (0 as i32), (480u64));
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d client (ep: %d) disconnected\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_disconnect\0".as_ptr()) as *const u8), (1379 as i32), ep_idx);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d client (ep: %d) disconnected\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_disconnect\0".as_ptr()) as *const u8), (1379 as i32), ep_idx);
                    }
                }
            }
        }
        if (((((*(ipa3_ctx)).ipa_hw_type) >= ((((17 as i32)) as u32)))) && ((((*(ipa3_ctx)).ipa_hw_type) != ((((23 as i32)) as u32))))) {
            ipa3_uc_debug_stats_dealloc(prot);
        }
        if ((((client_type) < ((((134 as i32)) as u32)))) && (((((client_type) & ((((1 as i32)) as u32)))) == ((0 as u32))))) {
            ipa3_delete_dflt_flt_rules(((ep_idx) as u32));
        }
        result = ipa3_smmu_map_eth_pipes(pipe, client_type, ((0 as i32)) != 0);
        if (result) != 0 {
            { {
}
_printk(((b"\x013ipa %s:%d failed to unmap SMMU %d\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_disconnect\0".as_ptr()) as *const u8), (1388 as i32), result) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to unmap SMMU %d\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_disconnect\0".as_ptr()) as *const u8), (1388 as i32), result);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to unmap SMMU %d\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_disconnect\0".as_ptr()) as *const u8), (1388 as i32), result);
                    }
                }
            }
        }
        ipa3_eth_release_client_mapping(pipe, id);
        if (((((*(ipa3_ctx)).ipa_hw_type) == ((((17 as i32)) as u32)))) && (((prot) == ((((1 as i32)) as u32))))) {
            r#type = (*((*(pipe)).client_info)).client_type;
            inst_id = (*((*(pipe)).client_info)).inst_id;
            eth_info = (((((((((((&raw mut (*(ipa3_ctx)).eth_info)) as *mut [ipa3_eth_info; 2])).wrapping_offset((r#type) as isize))) as *mut ipa3_eth_info)).wrapping_offset((inst_id) as isize))) as *mut ipa3_eth_info);
            if (!(((*(eth_info)).num_ch) != 0)) {
                result = ipa3_eth_uc_init_peripheral(((0 as i32)) != 0, (((1 as i32)) as u8), (0 as u64));
                if (result) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d failed to de-init peripheral %d\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_disconnect\0".as_ptr()) as *const u8), (1404 as i32), result) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to de-init peripheral %d\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_disconnect\0".as_ptr()) as *const u8), (1404 as i32), result);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to de-init peripheral %d\n\0".as_ptr()) as *const u8), ((b"ipa3_eth_disconnect\0".as_ptr()) as *const u8), (1404 as i32), result);
                                }
                            }
                        }
                    }
                    break '__lbl_fail;
                }
            }
        }
    } // label: fail
    {
        (log_info__3).file = (if !(strrchr(((b"ipa/ipa_v3/ipa_eth_i.c\0".as_ptr()) as *const u8), (47 as i32))).is_null() { (strrchr(((b"ipa/ipa_v3/ipa_eth_i.c\0".as_ptr()) as *const u8), (47 as i32))).wrapping_offset(((1 as i32)) as isize) } else { ((b"ipa/ipa_v3/ipa_eth_i.c\0".as_ptr()) as *mut u8) });
        (log_info__3).line = (1410 as i32);
        (log_info__3).r#type = (((1 as i32)) as u32);
        (log_info__3).id_string = ((b"ipa3_eth_disconnect\0".as_ptr()) as *const u8);
        ipa3_dec_client_disable_clks((((&raw mut (log_info__3))) as *mut ipa_active_client_logging_info));
    }
    return result;
    0 as i32
}

