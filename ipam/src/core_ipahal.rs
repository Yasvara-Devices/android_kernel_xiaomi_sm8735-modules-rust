// ===========================================================================
// LAYER 1: Module Core Logic — ipahal
// Source: qcom/opensource/dataipa/drivers/platform/msm/ipa/ipa_v3/ipahal/ipahal.c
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
    #[unsafe(no_mangle)]
    pub static mut ipahal_ctx: *mut ipahal_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_context);
    pub static mut ipahal_imm_cmd_name_to_str: [*const u8; 17] = unsafe { { let mut __init: [*const u8; 17] = core::mem::zeroed();
__init[0] = ((b"IPA_IMM_CMD_IP_V4_FILTER_INIT\0".as_ptr()) as *const u8);
__init[1] = ((b"IPA_IMM_CMD_IP_V6_FILTER_INIT\0".as_ptr()) as *const u8);
__init[2] = ((b"IPA_IMM_CMD_IP_V4_NAT_INIT\0".as_ptr()) as *const u8);
__init[3] = ((b"IPA_IMM_CMD_IP_V4_ROUTING_INIT\0".as_ptr()) as *const u8);
__init[4] = ((b"IPA_IMM_CMD_IP_V6_ROUTING_INIT\0".as_ptr()) as *const u8);
__init[5] = ((b"IPA_IMM_CMD_HDR_INIT_LOCAL\0".as_ptr()) as *const u8);
__init[6] = ((b"IPA_IMM_CMD_HDR_INIT_SYSTEM\0".as_ptr()) as *const u8);
__init[7] = ((b"IPA_IMM_CMD_REGISTER_WRITE\0".as_ptr()) as *const u8);
__init[8] = ((b"IPA_IMM_CMD_REGISTER_READ\0".as_ptr()) as *const u8);
__init[9] = ((b"IPA_IMM_CMD_NAT_DMA\0".as_ptr()) as *const u8);
__init[10] = ((b"IPA_IMM_CMD_IP_PACKET_INIT\0".as_ptr()) as *const u8);
__init[11] = ((b"IPA_IMM_CMD_DMA_SHARED_MEM\0".as_ptr()) as *const u8);
__init[12] = ((b"IPA_IMM_CMD_IP_PACKET_TAG_STATUS\0".as_ptr()) as *const u8);
__init[13] = ((b"IPA_IMM_CMD_DMA_TASK_32B_ADDR\0".as_ptr()) as *const u8);
__init[14] = ((b"IPA_IMM_CMD_TABLE_DMA\0".as_ptr()) as *const u8);
__init[15] = ((b"IPA_IMM_CMD_IP_V6_CT_INIT\0".as_ptr()) as *const u8);
__init[16] = ((b"IPA_IMM_CMD_IP_PACKET_INIT_EX\0".as_ptr()) as *const u8);
__init } };
    pub static mut ipahal_pkt_status_exception_to_str: [*const u8; 15] = unsafe { { let mut __init: [*const u8; 15] = core::mem::zeroed();
__init[0] = ((b"IPAHAL_PKT_STATUS_EXCEPTION_NONE\0".as_ptr()) as *const u8);
__init[1] = ((b"IPAHAL_PKT_STATUS_EXCEPTION_DEAGGR\0".as_ptr()) as *const u8);
__init[2] = ((b"IPAHAL_PKT_STATUS_EXCEPTION_IPTYPE\0".as_ptr()) as *const u8);
__init[3] = ((b"IPAHAL_PKT_STATUS_EXCEPTION_PACKET_LENGTH\0".as_ptr()) as *const u8);
__init[4] = ((b"IPAHAL_PKT_STATUS_EXCEPTION_PACKET_THRESHOLD\0".as_ptr()) as *const u8);
__init[5] = ((b"IPAHAL_PKT_STATUS_EXCEPTION_TTL\0".as_ptr()) as *const u8);
__init[6] = ((b"IPAHAL_PKT_STATUS_EXCEPTION_FRAG_RULE_MISS\0".as_ptr()) as *const u8);
__init[7] = ((b"IPAHAL_PKT_STATUS_EXCEPTION_SW_FILT\0".as_ptr()) as *const u8);
__init[8] = ((b"IPAHAL_PKT_STATUS_EXCEPTION_NAT\0".as_ptr()) as *const u8);
__init[9] = ((b"IPAHAL_PKT_STATUS_EXCEPTION_IPV6CT\0".as_ptr()) as *const u8);
__init[10] = ((b"IPAHAL_PKT_STATUS_EXCEPTION_UCP\0".as_ptr()) as *const u8);
__init[11] = ((b"IPAHAL_PKT_STATUS_EXCEPTION_INVALID_PIPE\0".as_ptr()) as *const u8);
__init[12] = ((b"IPAHAL_PKT_STATUS_EXCEPTION_HDRI\0".as_ptr()) as *const u8);
__init[13] = ((b"IPAHAL_PKT_STATUS_EXCEPTION_CSUM\0".as_ptr()) as *const u8);
__init } };
    pub static mut ipahal_imm_cmd_objs: [[ipahal_imm_cmd_obj; 17]; 26] = unsafe { { let mut __init: [[ipahal_imm_cmd_obj; 17]; 26] = core::mem::zeroed();
__init[10][0].construct = Some(ipa_imm_cmd_construct_ip_v4_filter_init);
__init[10][0].modify = Some(ipa_imm_cmd_modify_dummy);
__init[10][0].opcode = (((3 as i32)) as u16);
__init[10][1].construct = Some(ipa_imm_cmd_construct_ip_v6_filter_init);
__init[10][1].modify = Some(ipa_imm_cmd_modify_dummy);
__init[10][1].opcode = (((4 as i32)) as u16);
__init[10][2].construct = Some(ipa_imm_cmd_construct_ip_v4_nat_init);
__init[10][2].modify = Some(ipa_imm_cmd_modify_dummy);
__init[10][2].opcode = (((5 as i32)) as u16);
__init[10][3].construct = Some(ipa_imm_cmd_construct_ip_v4_routing_init);
__init[10][3].modify = Some(ipa_imm_cmd_modify_dummy);
__init[10][3].opcode = (((7 as i32)) as u16);
__init[10][4].construct = Some(ipa_imm_cmd_construct_ip_v6_routing_init);
__init[10][4].modify = Some(ipa_imm_cmd_modify_dummy);
__init[10][4].opcode = (((8 as i32)) as u16);
__init[10][5].construct = Some(ipa_imm_cmd_construct_hdr_init_local);
__init[10][5].modify = Some(ipa_imm_cmd_modify_dummy);
__init[10][5].opcode = (((9 as i32)) as u16);
__init[10][6].construct = Some(ipa_imm_cmd_construct_hdr_init_system);
__init[10][6].modify = Some(ipa_imm_cmd_modify_dummy);
__init[10][6].opcode = (((10 as i32)) as u16);
__init[10][7].construct = Some(ipa_imm_cmd_construct_register_write);
__init[10][7].modify = Some(ipa_imm_cmd_modify_dummy);
__init[10][7].opcode = (((12 as i32)) as u16);
__init[10][9].construct = Some(ipa_imm_cmd_construct_nat_dma);
__init[10][9].modify = Some(ipa_imm_cmd_modify_dummy);
__init[10][9].opcode = (((14 as i32)) as u16);
__init[10][10].construct = Some(ipa_imm_cmd_construct_ip_packet_init);
__init[10][10].modify = Some(ipa_imm_cmd_modify_dummy);
__init[10][10].opcode = (((16 as i32)) as u16);
__init[10][13].construct = Some(ipa_imm_cmd_construct_dma_task_32b_addr);
__init[10][13].modify = Some(ipa_imm_cmd_modify_dummy);
__init[10][13].opcode = (((17 as i32)) as u16);
__init[10][11].construct = Some(ipa_imm_cmd_construct_dma_shared_mem);
__init[10][11].modify = Some(ipa_imm_cmd_modify_dummy);
__init[10][11].opcode = (((19 as i32)) as u16);
__init[10][12].construct = Some(ipa_imm_cmd_construct_ip_packet_tag_status);
__init[10][12].modify = Some(ipa_imm_cmd_modify_dummy);
__init[10][12].opcode = (((20 as i32)) as u16);
__init[14][7].construct = Some(ipa_imm_cmd_construct_register_write_v_4_0);
__init[14][7].modify = Some(ipa_imm_cmd_modify_dummy);
__init[14][7].opcode = (((12 as i32)) as u16);
__init[14][9].construct = Some(ipa_imm_cmd_construct_dummy);
__init[14][9].modify = Some(ipa_imm_cmd_modify_dummy);
__init[14][9].opcode = ((((1 as i32)).wrapping_neg()) as u16);
__init[14][14].construct = Some(ipa_imm_cmd_construct_table_dma_ipav4);
__init[14][14].modify = Some(ipa_imm_cmd_modify_dummy);
__init[14][14].opcode = (((14 as i32)) as u16);
__init[14][11].construct = Some(ipa_imm_cmd_construct_dma_shared_mem_v_4_0);
__init[14][11].modify = Some(ipa_imm_cmd_modify_dummy);
__init[14][11].opcode = (((19 as i32)) as u16);
__init[14][15].construct = Some(ipa_imm_cmd_construct_ip_v6_ct_init);
__init[14][15].modify = Some(ipa_imm_cmd_modify_dummy);
__init[14][15].opcode = (((23 as i32)) as u16);
__init[21][10].construct = Some(ipa_imm_cmd_construct_ip_packet_init_v_5_0);
__init[21][10].modify = Some(ipa_imm_cmd_modify_dummy);
__init[21][10].opcode = (((16 as i32)) as u16);
__init[21][16].construct = Some(ipa_imm_cmd_construct_ip_packet_init_ex);
__init[21][16].modify = Some(ipa_imm_cmd_modify_ip_packet_init_ex);
__init[21][16].opcode = (((18 as i32)) as u16);
__init[22][8].construct = Some(ipa_imm_cmd_construct_register_read);
__init[22][8].modify = Some(ipa_imm_cmd_modify_dummy);
__init[22][8].opcode = (((13 as i32)) as u16);
__init[24][16].construct = Some(ipa_imm_cmd_construct_ip_packet_init_ex_v5_5);
__init[24][16].modify = Some(ipa_imm_cmd_modify_ip_packet_init_ex_v5_5);
__init[24][16].opcode = (((18 as i32)) as u16);
__init } };
    pub static mut ipahal_pkt_status_objs: [ipahal_pkt_status_obj; 26] = unsafe { { let mut __init: [ipahal_pkt_status_obj; 26] = core::mem::zeroed();
__init[10].size = (((32 as i32)) as u32);
__init[10].parse = Some(ipa_pkt_status_parse);
__init[10].parse_thin = Some(ipa_pkt_status_parse_thin);
__init[10].__parse_gen_pkt = Some(__ipa_parse_gen_pkt);
__init[10].__parse_frag_pkt = Some(__ipa_parse_frag_pkt);
__init[21].size = (((32 as i32)) as u32);
__init[21].parse = Some(ipa_pkt_status_parse_v5_0);
__init[21].parse_thin = Some(ipa_pkt_status_parse_thin_v5_0);
__init[21].__parse_gen_pkt = Some(__ipa_parse_gen_pkt_v5_0);
__init[21].__parse_frag_pkt = Some(__ipa_parse_frag_pkt_v5_0);
__init[24].size = (((32 as i32)) as u32);
__init[24].parse = Some(ipa_pkt_status_parse_v5_5);
__init[24].parse_thin = Some(ipa_pkt_status_parse_thin_v5_5);
__init[24].__parse_gen_pkt = Some(__ipa_parse_gen_pkt_v5_5);
__init[24].__parse_frag_pkt = Some(__ipa_parse_frag_pkt_v5_5);
__init } };
    pub static mut hdr_funcs: ipahal_hdr_funcs = unsafe { core::mem::zeroed() };
    pub static mut ipahal_qmap_parse_tbl: [ipahal_qmap_parse_s; 26] = unsafe { { let mut __init: [ipahal_qmap_parse_s; 26] = core::mem::zeroed();
__init[17].parse = Some(ipa_qmap_hdr_parse_v4_5);
__init[21].parse = Some(ipa_qmap_hdr_parse_v5_0);
__init[24].parse = Some(ipa_qmap_hdr_parse_v5_5);
__init } };
}
pub use __globals::ipahal_ctx;
use __globals::ipahal_imm_cmd_name_to_str;
use __globals::ipahal_pkt_status_exception_to_str;
use __globals::ipahal_imm_cmd_objs;
use __globals::ipahal_pkt_status_objs;
use __globals::hdr_funcs;
use __globals::ipahal_qmap_parse_tbl;

// source line 66
unsafe extern "C" fn ipa_imm_cmd_construct_dma_task_32b_addr(mut cmd: u32, mut params: *const core::ffi::c_void, mut is_atomic_ctx: bool) -> *mut ipahal_imm_cmd_pyld {
    let mut pyld: *mut ipahal_imm_cmd_pyld = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_imm_cmd_pyld);
    let mut data: *mut ipa_imm_cmd_hw_dma_task_32b_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_imm_cmd_hw_dma_task_32b_addr);
    let mut dma_params: *mut ipahal_imm_cmd_dma_task_32b_addr = ((params) as *mut ipahal_imm_cmd_dma_task_32b_addr);
    pyld = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((20 as u64), (if (((is_atomic_ctx) as i32)) != 0 { (2080 as u32) } else { (3264 as u32) }), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((20 as u64), (if (((is_atomic_ctx) as i32)) != 0 { (2080 as u32) } else { (3264 as u32) }), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipahal_imm_cmd_pyld);
    if core::hint::unlikely((!(!(pyld).is_null()))) {
        return pyld;
    }
    (*(pyld)).opcode = ((((((ipahal_imm_cmd_get_opcode(cmd)) as i32)).wrapping_add((256 as i32)))) as u16);
    (*(pyld)).len = (((16u64)) as u16);
    data = (((((&raw mut (*(pyld)).data)) as *mut u8)) as *mut ipa_imm_cmd_hw_dma_task_32b_addr);
    if core::hint::unlikely(((((*(dma_params)).size1) & ((((!((65535 as i32)))) as u32)))) != 0) {
        { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    {
    }
    __warn_printk(((b"Size1 is bigger than 16bit width 0x%x\n\0".as_ptr()) as *const u8), (*(dma_params)).size1);
    __kabi_asm_ipam_ipahal_103();
    {
    }
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    }
    if core::hint::unlikely(((((*(dma_params)).packet_size) & ((((!((65535 as i32)))) as u32)))) != 0) {
        { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    {
    }
    __warn_printk(((b"Pkt size is bigger than 16bit width 0x%x\n\0".as_ptr()) as *const u8), (*(dma_params)).packet_size);
    __kabi_asm_ipam_ipahal_104();
    {
    }
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    }
    ipa_imm_cmd_hw_dma_task_32b_addr::__bf_set_cmplt(((data) as *mut ipa_imm_cmd_hw_dma_task_32b_addr), (((if ((((*(dma_params)).cmplt) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) as u64));
    ipa_imm_cmd_hw_dma_task_32b_addr::__bf_set_eof(((data) as *mut ipa_imm_cmd_hw_dma_task_32b_addr), (((if ((((*(dma_params)).eof) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) as u64));
    ipa_imm_cmd_hw_dma_task_32b_addr::__bf_set_flsh(((data) as *mut ipa_imm_cmd_hw_dma_task_32b_addr), (((if ((((*(dma_params)).flsh) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) as u64));
    ipa_imm_cmd_hw_dma_task_32b_addr::__bf_set_lock(((data) as *mut ipa_imm_cmd_hw_dma_task_32b_addr), (((if ((((*(dma_params)).lock) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) as u64));
    ipa_imm_cmd_hw_dma_task_32b_addr::__bf_set_unlock(((data) as *mut ipa_imm_cmd_hw_dma_task_32b_addr), (((if ((((*(dma_params)).unlock) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) as u64));
    ipa_imm_cmd_hw_dma_task_32b_addr::__bf_set_size1(((data) as *mut ipa_imm_cmd_hw_dma_task_32b_addr), (((*(dma_params)).size1) as u64));
    ipa_imm_cmd_hw_dma_task_32b_addr::__bf_set_addr1(((data) as *mut ipa_imm_cmd_hw_dma_task_32b_addr), (((*(dma_params)).addr1) as u64));
    ipa_imm_cmd_hw_dma_task_32b_addr::__bf_set_packet_size(((data) as *mut ipa_imm_cmd_hw_dma_task_32b_addr), (((*(dma_params)).packet_size) as u64));
    return pyld;
}

// source line 103
unsafe extern "C" fn ipa_imm_cmd_construct_ip_packet_tag_status(mut cmd: u32, mut params: *const core::ffi::c_void, mut is_atomic_ctx: bool) -> *mut ipahal_imm_cmd_pyld {
    let mut pyld: *mut ipahal_imm_cmd_pyld = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_imm_cmd_pyld);
    let mut data: *mut ipa_imm_cmd_hw_ip_packet_tag_status = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_imm_cmd_hw_ip_packet_tag_status);
    let mut tag_params: *mut ipahal_imm_cmd_ip_packet_tag_status = ((params) as *mut ipahal_imm_cmd_ip_packet_tag_status);
    pyld = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((12 as u64), (if (((is_atomic_ctx) as i32)) != 0 { (2080 as u32) } else { (3264 as u32) }), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((12 as u64), (if (((is_atomic_ctx) as i32)) != 0 { (2080 as u32) } else { (3264 as u32) }), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipahal_imm_cmd_pyld);
    if core::hint::unlikely((!(!(pyld).is_null()))) {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d kzalloc err\n\0".as_ptr()) as *const u8), ((b"ipa_imm_cmd_construct_ip_packet_tag_status\0".as_ptr()) as *const u8), (113 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d kzalloc err\n\0".as_ptr()) as *const u8), ((b"ipa_imm_cmd_construct_ip_packet_tag_status\0".as_ptr()) as *const u8), (113 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d kzalloc err\n\0".as_ptr()) as *const u8), ((b"ipa_imm_cmd_construct_ip_packet_tag_status\0".as_ptr()) as *const u8), (113 as i32));
                }
            }
        }
        return pyld;
    }
    (*(pyld)).opcode = ipahal_imm_cmd_get_opcode(cmd);
    (*(pyld)).len = (((8u64)) as u16);
    data = (((((&raw mut (*(pyld)).data)) as *mut u8)) as *mut ipa_imm_cmd_hw_ip_packet_tag_status);
    if core::hint::unlikely(((((*(tag_params)).tag) & ((((!((281474976710655 as i64)))) as u64)))) != 0) {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d tag is bigger than 48bit width 0x%llx\n\0".as_ptr()) as *const u8), ((b"ipa_imm_cmd_construct_ip_packet_tag_status\0".as_ptr()) as *const u8), (122 as i32), (*(tag_params)).tag) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d tag is bigger than 48bit width 0x%llx\n\0".as_ptr()) as *const u8), ((b"ipa_imm_cmd_construct_ip_packet_tag_status\0".as_ptr()) as *const u8), (122 as i32), (*(tag_params)).tag);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d tag is bigger than 48bit width 0x%llx\n\0".as_ptr()) as *const u8), ((b"ipa_imm_cmd_construct_ip_packet_tag_status\0".as_ptr()) as *const u8), (122 as i32), (*(tag_params)).tag);
                }
            }
        }
        { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipahal_105();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    }
    ipa_imm_cmd_hw_ip_packet_tag_status::__bf_set_tag(((data) as *mut ipa_imm_cmd_hw_ip_packet_tag_status), (*(tag_params)).tag);
    return pyld;
}

// source line 130
unsafe extern "C" fn ipa_imm_cmd_construct_dma_shared_mem(mut cmd: u32, mut params: *const core::ffi::c_void, mut is_atomic_ctx: bool) -> *mut ipahal_imm_cmd_pyld {
    let mut pyld: *mut ipahal_imm_cmd_pyld = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_imm_cmd_pyld);
    let mut data: *mut ipa_imm_cmd_hw_dma_shared_mem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_imm_cmd_hw_dma_shared_mem);
    let mut mem_params: *mut ipahal_imm_cmd_dma_shared_mem = ((params) as *mut ipahal_imm_cmd_dma_shared_mem);
    pyld = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((20 as u64), (if (((is_atomic_ctx) as i32)) != 0 { (2080 as u32) } else { (3264 as u32) }), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((20 as u64), (if (((is_atomic_ctx) as i32)) != 0 { (2080 as u32) } else { (3264 as u32) }), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipahal_imm_cmd_pyld);
    if core::hint::unlikely((!(!(pyld).is_null()))) {
        return pyld;
    }
    (*(pyld)).opcode = ipahal_imm_cmd_get_opcode(cmd);
    (*(pyld)).len = (((16u64)) as u16);
    data = (((((&raw mut (*(pyld)).data)) as *mut u8)) as *mut ipa_imm_cmd_hw_dma_shared_mem);
    if core::hint::unlikely(((((*(mem_params)).size) & ((((!((65535 as i32)))) as u32)))) != 0) {
        { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    {
    }
    __warn_printk(((b"Size is bigger than 16bit width 0x%x\n\0".as_ptr()) as *const u8), (*(mem_params)).size);
    __kabi_asm_ipam_ipahal_106();
    {
    }
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    }
    if core::hint::unlikely(((((*(mem_params)).local_addr) & ((((!((65535 as i32)))) as u32)))) != 0) {
        { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    {
    }
    __warn_printk(((b"Local addr is bigger than 16bit width 0x%x\n\0".as_ptr()) as *const u8), (*(mem_params)).local_addr);
    __kabi_asm_ipam_ipahal_107();
    {
    }
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    }
    ipa_imm_cmd_hw_dma_shared_mem::__bf_set_direction(((data) as *mut ipa_imm_cmd_hw_dma_shared_mem), (((if ((((*(mem_params)).is_read) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) as u64));
    ipa_imm_cmd_hw_dma_shared_mem::__bf_set_size(((data) as *mut ipa_imm_cmd_hw_dma_shared_mem), (((*(mem_params)).size) as u64));
    ipa_imm_cmd_hw_dma_shared_mem::__bf_set_local_addr(((data) as *mut ipa_imm_cmd_hw_dma_shared_mem), (((*(mem_params)).local_addr) as u64));
    ipa_imm_cmd_hw_dma_shared_mem::__bf_set_system_addr(((data) as *mut ipa_imm_cmd_hw_dma_shared_mem), (*(mem_params)).system_addr);
    ipa_imm_cmd_hw_dma_shared_mem::__bf_set_skip_pipeline_clear(((data) as *mut ipa_imm_cmd_hw_dma_shared_mem), (((if ((((*(mem_params)).skip_pipeline_clear) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) as u64));
    match (((*(mem_params)).pipeline_clear_options) as i128) {
        0 => '__kf_sw_1: {
            ipa_imm_cmd_hw_dma_shared_mem::__bf_set_pipeline_clear_options(((data) as *mut ipa_imm_cmd_hw_dma_shared_mem), (0 as u64));
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            ipa_imm_cmd_hw_dma_shared_mem::__bf_set_pipeline_clear_options(((data) as *mut ipa_imm_cmd_hw_dma_shared_mem), (((1 as i32)) as u64));
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            ipa_imm_cmd_hw_dma_shared_mem::__bf_set_pipeline_clear_options(((data) as *mut ipa_imm_cmd_hw_dma_shared_mem), (((2 as i32)) as u64));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x013ipahal %s:%d unsupported pipline clear option %d\n\0".as_ptr()) as *const u8), ((b"ipa_imm_cmd_construct_dma_shared_mem\0".as_ptr()) as *const u8), (171 as i32), (*(mem_params)).pipeline_clear_options) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d unsupported pipline clear option %d\n\0".as_ptr()) as *const u8), ((b"ipa_imm_cmd_construct_dma_shared_mem\0".as_ptr()) as *const u8), (171 as i32), (*(mem_params)).pipeline_clear_options);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d unsupported pipline clear option %d\n\0".as_ptr()) as *const u8), ((b"ipa_imm_cmd_construct_dma_shared_mem\0".as_ptr()) as *const u8), (171 as i32), (*(mem_params)).pipeline_clear_options);
                    }
                }
            }
            { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipahal_108();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
        },
    }
    return pyld;
}

// source line 178
unsafe extern "C" fn ipa_imm_cmd_construct_dma_shared_mem_v_4_0(mut cmd: u32, mut params: *const core::ffi::c_void, mut is_atomic_ctx: bool) -> *mut ipahal_imm_cmd_pyld {
    let mut pyld: *mut ipahal_imm_cmd_pyld = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_imm_cmd_pyld);
    let mut data: *mut ipa_imm_cmd_hw_dma_shared_mem_v_4_0 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_imm_cmd_hw_dma_shared_mem_v_4_0);
    let mut mem_params: *mut ipahal_imm_cmd_dma_shared_mem = ((params) as *mut ipahal_imm_cmd_dma_shared_mem);
    if core::hint::unlikely(((((*(mem_params)).size) & ((((!((65535 as i32)))) as u32)))) != 0) {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d Size is bigger than 16bit width 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa_imm_cmd_construct_dma_shared_mem_v_4_0\0".as_ptr()) as *const u8), (188 as i32), (*(mem_params)).size) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Size is bigger than 16bit width 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa_imm_cmd_construct_dma_shared_mem_v_4_0\0".as_ptr()) as *const u8), (188 as i32), (*(mem_params)).size);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Size is bigger than 16bit width 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa_imm_cmd_construct_dma_shared_mem_v_4_0\0".as_ptr()) as *const u8), (188 as i32), (*(mem_params)).size);
                }
            }
        }
        { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipahal_109();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_imm_cmd_pyld);
    }
    if core::hint::unlikely(((((*(mem_params)).local_addr) & ((((!((65535 as i32)))) as u32)))) != 0) {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d Local addr is bigger than 16bit width 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa_imm_cmd_construct_dma_shared_mem_v_4_0\0".as_ptr()) as *const u8), (194 as i32), (*(mem_params)).local_addr) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Local addr is bigger than 16bit width 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa_imm_cmd_construct_dma_shared_mem_v_4_0\0".as_ptr()) as *const u8), (194 as i32), (*(mem_params)).local_addr);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Local addr is bigger than 16bit width 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa_imm_cmd_construct_dma_shared_mem_v_4_0\0".as_ptr()) as *const u8), (194 as i32), (*(mem_params)).local_addr);
                }
            }
        }
        { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipahal_110();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_imm_cmd_pyld);
    }
    pyld = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((20 as u64), (if (((is_atomic_ctx) as i32)) != 0 { (2080 as u32) } else { (3264 as u32) }), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((20 as u64), (if (((is_atomic_ctx) as i32)) != 0 { (2080 as u32) } else { (3264 as u32) }), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipahal_imm_cmd_pyld);
    if core::hint::unlikely((!(!(pyld).is_null()))) {
        { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipahal_111();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
        return pyld;
    }
    (*(pyld)).opcode = ipahal_imm_cmd_get_opcode(cmd);
    (*(pyld)).len = (((16u64)) as u16);
    data = (((((&raw mut (*(pyld)).data)) as *mut u8)) as *mut ipa_imm_cmd_hw_dma_shared_mem_v_4_0);
    ipa_imm_cmd_hw_dma_shared_mem_v_4_0::__bf_set_direction(((data) as *mut ipa_imm_cmd_hw_dma_shared_mem_v_4_0), (((if ((((*(mem_params)).is_read) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) as u64));
    ipa_imm_cmd_hw_dma_shared_mem_v_4_0::__bf_set_clear_after_read(((data) as *mut ipa_imm_cmd_hw_dma_shared_mem_v_4_0), (((*(mem_params)).clear_after_read) as u64));
    ipa_imm_cmd_hw_dma_shared_mem_v_4_0::__bf_set_size(((data) as *mut ipa_imm_cmd_hw_dma_shared_mem_v_4_0), (((*(mem_params)).size) as u64));
    ipa_imm_cmd_hw_dma_shared_mem_v_4_0::__bf_set_local_addr(((data) as *mut ipa_imm_cmd_hw_dma_shared_mem_v_4_0), (((*(mem_params)).local_addr) as u64));
    ipa_imm_cmd_hw_dma_shared_mem_v_4_0::__bf_set_system_addr(((data) as *mut ipa_imm_cmd_hw_dma_shared_mem_v_4_0), (*(mem_params)).system_addr);
    { let __lp = ((&raw mut (*(pyld)).opcode)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((if ((((*(mem_params)).skip_pipeline_clear) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) << (((8 as i32)) as u32))) as u16))); *__lp = __nv; __nv };
    match (((*(mem_params)).pipeline_clear_options) as i128) {
        0 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            { let __lp = ((&raw mut (*(pyld)).opcode)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((512 as i32)) as u16))); *__lp = __nv; __nv };
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            { let __lp = ((&raw mut (*(pyld)).opcode)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((1024 as i32)) as u16))); *__lp = __nv; __nv };
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x013ipahal %s:%d unsupported pipline clear option %d\n\0".as_ptr()) as *const u8), ((b"ipa_imm_cmd_construct_dma_shared_mem_v_4_0\0".as_ptr()) as *const u8), (226 as i32), (*(mem_params)).pipeline_clear_options) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d unsupported pipline clear option %d\n\0".as_ptr()) as *const u8), ((b"ipa_imm_cmd_construct_dma_shared_mem_v_4_0\0".as_ptr()) as *const u8), (226 as i32), (*(mem_params)).pipeline_clear_options);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d unsupported pipline clear option %d\n\0".as_ptr()) as *const u8), ((b"ipa_imm_cmd_construct_dma_shared_mem_v_4_0\0".as_ptr()) as *const u8), (226 as i32), (*(mem_params)).pipeline_clear_options);
                    }
                }
            }
            { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipahal_112();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
        },
    }
    return pyld;
}

// source line 233
unsafe extern "C" fn ipa_imm_cmd_construct_register_write(mut cmd: u32, mut params: *const core::ffi::c_void, mut is_atomic_ctx: bool) -> *mut ipahal_imm_cmd_pyld {
    let mut pyld: *mut ipahal_imm_cmd_pyld = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_imm_cmd_pyld);
    let mut data: *mut ipa_imm_cmd_hw_register_write = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_imm_cmd_hw_register_write);
    let mut regwrt_params: *mut ipahal_imm_cmd_register_write = ((params) as *mut ipahal_imm_cmd_register_write);
    pyld = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((20 as u64), (if (((is_atomic_ctx) as i32)) != 0 { (2080 as u32) } else { (3264 as u32) }), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((20 as u64), (if (((is_atomic_ctx) as i32)) != 0 { (2080 as u32) } else { (3264 as u32) }), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipahal_imm_cmd_pyld);
    if core::hint::unlikely((!(!(pyld).is_null()))) {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d kzalloc err\n\0".as_ptr()) as *const u8), ((b"ipa_imm_cmd_construct_register_write\0".as_ptr()) as *const u8), (243 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d kzalloc err\n\0".as_ptr()) as *const u8), ((b"ipa_imm_cmd_construct_register_write\0".as_ptr()) as *const u8), (243 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d kzalloc err\n\0".as_ptr()) as *const u8), ((b"ipa_imm_cmd_construct_register_write\0".as_ptr()) as *const u8), (243 as i32));
                }
            }
        }
        return pyld;
    }
    (*(pyld)).opcode = ipahal_imm_cmd_get_opcode(cmd);
    (*(pyld)).len = (((16u64)) as u16);
    data = (((((&raw mut (*(pyld)).data)) as *mut u8)) as *mut ipa_imm_cmd_hw_register_write);
    if core::hint::unlikely(((((*(regwrt_params)).offset) & ((((!((65535 as i32)))) as u32)))) != 0) {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d Offset is bigger than 16bit width 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa_imm_cmd_construct_register_write\0".as_ptr()) as *const u8), (252 as i32), (*(regwrt_params)).offset) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Offset is bigger than 16bit width 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa_imm_cmd_construct_register_write\0".as_ptr()) as *const u8), (252 as i32), (*(regwrt_params)).offset);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Offset is bigger than 16bit width 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa_imm_cmd_construct_register_write\0".as_ptr()) as *const u8), (252 as i32), (*(regwrt_params)).offset);
                }
            }
        }
        { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipahal_113();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    }
    ipa_imm_cmd_hw_register_write::__bf_set_offset(((data) as *mut ipa_imm_cmd_hw_register_write), (((*(regwrt_params)).offset) as u64));
    ipa_imm_cmd_hw_register_write::__bf_set_value(((data) as *mut ipa_imm_cmd_hw_register_write), (((*(regwrt_params)).value) as u64));
    ipa_imm_cmd_hw_register_write::__bf_set_value_mask(((data) as *mut ipa_imm_cmd_hw_register_write), (((*(regwrt_params)).value_mask) as u64));
    ipa_imm_cmd_hw_register_write::__bf_set_skip_pipeline_clear(((data) as *mut ipa_imm_cmd_hw_register_write), (((if ((((*(regwrt_params)).skip_pipeline_clear) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) as u64));
    match (((*(regwrt_params)).pipeline_clear_options) as i128) {
        0 => '__kf_sw_1: {
            ipa_imm_cmd_hw_register_write::__bf_set_pipeline_clear_options(((data) as *mut ipa_imm_cmd_hw_register_write), (0 as u64));
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            ipa_imm_cmd_hw_register_write::__bf_set_pipeline_clear_options(((data) as *mut ipa_imm_cmd_hw_register_write), (((1 as i32)) as u64));
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            ipa_imm_cmd_hw_register_write::__bf_set_pipeline_clear_options(((data) as *mut ipa_imm_cmd_hw_register_write), (((2 as i32)) as u64));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x013ipahal %s:%d unsupported pipline clear option %d\n\0".as_ptr()) as *const u8), ((b"ipa_imm_cmd_construct_register_write\0".as_ptr()) as *const u8), (272 as i32), (*(regwrt_params)).pipeline_clear_options) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d unsupported pipline clear option %d\n\0".as_ptr()) as *const u8), ((b"ipa_imm_cmd_construct_register_write\0".as_ptr()) as *const u8), (272 as i32), (*(regwrt_params)).pipeline_clear_options);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d unsupported pipline clear option %d\n\0".as_ptr()) as *const u8), ((b"ipa_imm_cmd_construct_register_write\0".as_ptr()) as *const u8), (272 as i32), (*(regwrt_params)).pipeline_clear_options);
                    }
                }
            }
            { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipahal_114();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
        },
    }
    return pyld;
}

// source line 279
unsafe extern "C" fn ipa_imm_cmd_construct_register_write_v_4_0(mut cmd: u32, mut params: *const core::ffi::c_void, mut is_atomic_ctx: bool) -> *mut ipahal_imm_cmd_pyld {
    let mut pyld: *mut ipahal_imm_cmd_pyld = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_imm_cmd_pyld);
    let mut data: *mut ipa_imm_cmd_hw_register_write_v_4_0 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_imm_cmd_hw_register_write_v_4_0);
    let mut regwrt_params: *mut ipahal_imm_cmd_register_write = ((params) as *mut ipahal_imm_cmd_register_write);
    if core::hint::unlikely(((((*(regwrt_params)).offset) & ((((!((65535 as i32)))) as u32)))) != 0) {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d Offset is bigger than 16bit width 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa_imm_cmd_construct_register_write_v_4_0\0".as_ptr()) as *const u8), (289 as i32), (*(regwrt_params)).offset) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Offset is bigger than 16bit width 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa_imm_cmd_construct_register_write_v_4_0\0".as_ptr()) as *const u8), (289 as i32), (*(regwrt_params)).offset);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Offset is bigger than 16bit width 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa_imm_cmd_construct_register_write_v_4_0\0".as_ptr()) as *const u8), (289 as i32), (*(regwrt_params)).offset);
                }
            }
        }
        { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipahal_115();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_imm_cmd_pyld);
    }
    pyld = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((20 as u64), (if (((is_atomic_ctx) as i32)) != 0 { (2080 as u32) } else { (3264 as u32) }), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((20 as u64), (if (((is_atomic_ctx) as i32)) != 0 { (2080 as u32) } else { (3264 as u32) }), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipahal_imm_cmd_pyld);
    if core::hint::unlikely((!(!(pyld).is_null()))) {
        { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipahal_116();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
        return pyld;
    }
    (*(pyld)).opcode = ipahal_imm_cmd_get_opcode(cmd);
    (*(pyld)).len = (((16u64)) as u16);
    data = (((((&raw mut (*(pyld)).data)) as *mut u8)) as *mut ipa_imm_cmd_hw_register_write_v_4_0);
    ipa_imm_cmd_hw_register_write_v_4_0::__bf_set_offset(((data) as *mut ipa_imm_cmd_hw_register_write_v_4_0), (((*(regwrt_params)).offset) as u64));
    ipa_imm_cmd_hw_register_write_v_4_0::__bf_set_offset_high(((data) as *mut ipa_imm_cmd_hw_register_write_v_4_0), (((((*(regwrt_params)).offset) >> (((16 as i32)) as u32))) as u64));
    ipa_imm_cmd_hw_register_write_v_4_0::__bf_set_value(((data) as *mut ipa_imm_cmd_hw_register_write_v_4_0), (((*(regwrt_params)).value) as u64));
    ipa_imm_cmd_hw_register_write_v_4_0::__bf_set_value_mask(((data) as *mut ipa_imm_cmd_hw_register_write_v_4_0), (((*(regwrt_params)).value_mask) as u64));
    { let __lp = ((&raw mut (*(pyld)).opcode)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((if ((((*(regwrt_params)).skip_pipeline_clear) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) << (((8 as i32)) as u32))) as u16))); *__lp = __nv; __nv };
    match (((*(regwrt_params)).pipeline_clear_options) as i128) {
        0 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            { let __lp = ((&raw mut (*(pyld)).opcode)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((512 as i32)) as u16))); *__lp = __nv; __nv };
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            { let __lp = ((&raw mut (*(pyld)).opcode)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((1024 as i32)) as u16))); *__lp = __nv; __nv };
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x013ipahal %s:%d unsupported pipline clear option %d\n\0".as_ptr()) as *const u8), ((b"ipa_imm_cmd_construct_register_write_v_4_0\0".as_ptr()) as *const u8), (320 as i32), (*(regwrt_params)).pipeline_clear_options) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d unsupported pipline clear option %d\n\0".as_ptr()) as *const u8), ((b"ipa_imm_cmd_construct_register_write_v_4_0\0".as_ptr()) as *const u8), (320 as i32), (*(regwrt_params)).pipeline_clear_options);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d unsupported pipline clear option %d\n\0".as_ptr()) as *const u8), ((b"ipa_imm_cmd_construct_register_write_v_4_0\0".as_ptr()) as *const u8), (320 as i32), (*(regwrt_params)).pipeline_clear_options);
                    }
                }
            }
            { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipahal_117();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
        },
    }
    return pyld;
}

// source line 327
unsafe extern "C" fn ipa_imm_cmd_construct_register_read(mut cmd: u32, mut params: *const core::ffi::c_void, mut is_atomic_ctx: bool) -> *mut ipahal_imm_cmd_pyld {
    let mut pyld: *mut ipahal_imm_cmd_pyld = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_imm_cmd_pyld);
    let mut data: *mut ipa_imm_cmd_hw_register_read = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_imm_cmd_hw_register_read);
    let mut regrd_params: *mut ipahal_imm_cmd_register_read = ((params) as *mut ipahal_imm_cmd_register_read);
    if core::hint::unlikely(((((*(regrd_params)).offset) & ((((!((65535 as i32)))) as u32)))) != 0) {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d Offset is bigger than 16bit width 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa_imm_cmd_construct_register_read\0".as_ptr()) as *const u8), (337 as i32), (*(regrd_params)).offset) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Offset is bigger than 16bit width 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa_imm_cmd_construct_register_read\0".as_ptr()) as *const u8), (337 as i32), (*(regrd_params)).offset);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Offset is bigger than 16bit width 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa_imm_cmd_construct_register_read\0".as_ptr()) as *const u8), (337 as i32), (*(regrd_params)).offset);
                }
            }
        }
        { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipahal_118();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_imm_cmd_pyld);
    }
    pyld = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((12 as u64), (if (((is_atomic_ctx) as i32)) != 0 { (2080 as u32) } else { (3264 as u32) }), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((12 as u64), (if (((is_atomic_ctx) as i32)) != 0 { (2080 as u32) } else { (3264 as u32) }), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipahal_imm_cmd_pyld);
    if core::hint::unlikely((!(!(pyld).is_null()))) {
        { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipahal_119();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
        return pyld;
    }
    (*(pyld)).opcode = ipahal_imm_cmd_get_opcode(cmd);
    (*(pyld)).len = (((8u64)) as u16);
    data = (((((&raw mut (*(pyld)).data)) as *mut u8)) as *mut ipa_imm_cmd_hw_register_read);
    ipa_imm_cmd_hw_register_read::__bf_set_offset(((data) as *mut ipa_imm_cmd_hw_register_read), (((*(regrd_params)).offset) as u64));
    ipa_imm_cmd_hw_register_read::__bf_set_offset_high(((data) as *mut ipa_imm_cmd_hw_register_read), (((((*(regrd_params)).offset) >> (((16 as i32)) as u32))) as u64));
    ipa_imm_cmd_hw_register_read::__bf_set_sys_addr(((data) as *mut ipa_imm_cmd_hw_register_read), (((*(regrd_params)).sys_addr) as u64));
    { let __lp = ((&raw mut (*(pyld)).opcode)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((if ((((*(regrd_params)).skip_pipeline_clear) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) << (((8 as i32)) as u32))) as u16))); *__lp = __nv; __nv };
    match (((*(regrd_params)).pipeline_clear_options) as i128) {
        0 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            { let __lp = ((&raw mut (*(pyld)).opcode)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((512 as i32)) as u16))); *__lp = __nv; __nv };
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            { let __lp = ((&raw mut (*(pyld)).opcode)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((1024 as i32)) as u16))); *__lp = __nv; __nv };
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x013ipahal %s:%d unsupported pipline clear option %d\n\0".as_ptr()) as *const u8), ((b"ipa_imm_cmd_construct_register_read\0".as_ptr()) as *const u8), (367 as i32), (*(regrd_params)).pipeline_clear_options) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d unsupported pipline clear option %d\n\0".as_ptr()) as *const u8), ((b"ipa_imm_cmd_construct_register_read\0".as_ptr()) as *const u8), (367 as i32), (*(regrd_params)).pipeline_clear_options);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d unsupported pipline clear option %d\n\0".as_ptr()) as *const u8), ((b"ipa_imm_cmd_construct_register_read\0".as_ptr()) as *const u8), (367 as i32), (*(regrd_params)).pipeline_clear_options);
                    }
                }
            }
            { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipahal_120();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
        },
    }
    return pyld;
}

// source line 374
unsafe extern "C" fn ipa_imm_cmd_construct_ip_packet_init(mut cmd: u32, mut params: *const core::ffi::c_void, mut is_atomic_ctx: bool) -> *mut ipahal_imm_cmd_pyld {
    let mut pyld: *mut ipahal_imm_cmd_pyld = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_imm_cmd_pyld);
    let mut data: *mut ipa_imm_cmd_hw_ip_packet_init = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_imm_cmd_hw_ip_packet_init);
    let mut pktinit_params: *mut ipahal_imm_cmd_ip_packet_init = ((params) as *mut ipahal_imm_cmd_ip_packet_init);
    pyld = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((12 as u64), (if (((is_atomic_ctx) as i32)) != 0 { (2080 as u32) } else { (3264 as u32) }), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((12 as u64), (if (((is_atomic_ctx) as i32)) != 0 { (2080 as u32) } else { (3264 as u32) }), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipahal_imm_cmd_pyld);
    if core::hint::unlikely((!(!(pyld).is_null()))) {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d kzalloc err\n\0".as_ptr()) as *const u8), ((b"ipa_imm_cmd_construct_ip_packet_init\0".as_ptr()) as *const u8), (384 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d kzalloc err\n\0".as_ptr()) as *const u8), ((b"ipa_imm_cmd_construct_ip_packet_init\0".as_ptr()) as *const u8), (384 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d kzalloc err\n\0".as_ptr()) as *const u8), ((b"ipa_imm_cmd_construct_ip_packet_init\0".as_ptr()) as *const u8), (384 as i32));
                }
            }
        }
        return pyld;
    }
    (*(pyld)).opcode = ipahal_imm_cmd_get_opcode(cmd);
    (*(pyld)).len = (((8u64)) as u16);
    data = (((((&raw mut (*(pyld)).data)) as *mut u8)) as *mut ipa_imm_cmd_hw_ip_packet_init);
    if core::hint::unlikely(((((*(pktinit_params)).destination_pipe_index) & ((((!((31 as i32)))) as u32)))) != 0) {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d Dst pipe idx is bigger than 5bit width 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa_imm_cmd_construct_ip_packet_init\0".as_ptr()) as *const u8), (393 as i32), (*(pktinit_params)).destination_pipe_index) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Dst pipe idx is bigger than 5bit width 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa_imm_cmd_construct_ip_packet_init\0".as_ptr()) as *const u8), (393 as i32), (*(pktinit_params)).destination_pipe_index);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Dst pipe idx is bigger than 5bit width 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa_imm_cmd_construct_ip_packet_init\0".as_ptr()) as *const u8), (393 as i32), (*(pktinit_params)).destination_pipe_index);
                }
            }
        }
        { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipahal_121();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    }
    ipa_imm_cmd_hw_ip_packet_init::__bf_set_destination_pipe_index(((data) as *mut ipa_imm_cmd_hw_ip_packet_init), (((*(pktinit_params)).destination_pipe_index) as u64));
    return pyld;
}

// source line 401
unsafe extern "C" fn ipa_imm_cmd_construct_ip_packet_init_v_5_0(mut cmd: u32, mut params: *const core::ffi::c_void, mut is_atomic_ctx: bool) -> *mut ipahal_imm_cmd_pyld {
    let mut pyld: *mut ipahal_imm_cmd_pyld = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_imm_cmd_pyld);
    let mut data: *mut ipa_imm_cmd_hw_ip_packet_init_v_5_0 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_imm_cmd_hw_ip_packet_init_v_5_0);
    let mut pktinit_params: *mut ipahal_imm_cmd_ip_packet_init = ((params) as *mut ipahal_imm_cmd_ip_packet_init);
    pyld = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((12 as u64), (if (((is_atomic_ctx) as i32)) != 0 { (2080 as u32) } else { (3264 as u32) }), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((12 as u64), (if (((is_atomic_ctx) as i32)) != 0 { (2080 as u32) } else { (3264 as u32) }), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipahal_imm_cmd_pyld);
    if core::hint::unlikely((!(!(pyld).is_null()))) {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d kzalloc err\n\0".as_ptr()) as *const u8), ((b"ipa_imm_cmd_construct_ip_packet_init_v_5_0\0".as_ptr()) as *const u8), (411 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d kzalloc err\n\0".as_ptr()) as *const u8), ((b"ipa_imm_cmd_construct_ip_packet_init_v_5_0\0".as_ptr()) as *const u8), (411 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d kzalloc err\n\0".as_ptr()) as *const u8), ((b"ipa_imm_cmd_construct_ip_packet_init_v_5_0\0".as_ptr()) as *const u8), (411 as i32));
                }
            }
        }
        return pyld;
    }
    (*(pyld)).opcode = ipahal_imm_cmd_get_opcode(cmd);
    (*(pyld)).len = (((8u64)) as u16);
    data = (((((&raw mut (*(pyld)).data)) as *mut u8)) as *mut ipa_imm_cmd_hw_ip_packet_init_v_5_0);
    if core::hint::unlikely(((((*(pktinit_params)).destination_pipe_index) & ((((!((255 as i32)))) as u32)))) != 0) {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d Dst pipe idx is bigger than 8bit width 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa_imm_cmd_construct_ip_packet_init_v_5_0\0".as_ptr()) as *const u8), (420 as i32), (*(pktinit_params)).destination_pipe_index) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Dst pipe idx is bigger than 8bit width 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa_imm_cmd_construct_ip_packet_init_v_5_0\0".as_ptr()) as *const u8), (420 as i32), (*(pktinit_params)).destination_pipe_index);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Dst pipe idx is bigger than 8bit width 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa_imm_cmd_construct_ip_packet_init_v_5_0\0".as_ptr()) as *const u8), (420 as i32), (*(pktinit_params)).destination_pipe_index);
                }
            }
        }
        { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipahal_122();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    }
    ipa_imm_cmd_hw_ip_packet_init_v_5_0::__bf_set_destination_pipe_index(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_v_5_0), (((*(pktinit_params)).destination_pipe_index) as u64));
    return pyld;
}

// source line 428
unsafe extern "C" fn ipa_imm_cmd_construct_ip_packet_init_ex(mut cmd: u32, mut params: *const core::ffi::c_void, mut is_atomic_ctx: bool) -> *mut ipahal_imm_cmd_pyld {
    let mut pyld: *mut ipahal_imm_cmd_pyld = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_imm_cmd_pyld);
    let mut data: *mut ipa_imm_cmd_hw_ip_packet_init_ex = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_imm_cmd_hw_ip_packet_init_ex);
    let mut packet_init_ex_params: *mut ipahal_imm_cmd_ip_packet_init_ex = ((params) as *mut ipahal_imm_cmd_ip_packet_init_ex);
    pyld = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((20 as u64), (if (((is_atomic_ctx) as i32)) != 0 { (2080 as u32) } else { (3264 as u32) }), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((20 as u64), (if (((is_atomic_ctx) as i32)) != 0 { (2080 as u32) } else { (3264 as u32) }), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipahal_imm_cmd_pyld);
    if core::hint::unlikely((!(!(pyld).is_null()))) {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d kzalloc err\n\0".as_ptr()) as *const u8), ((b"ipa_imm_cmd_construct_ip_packet_init_ex\0".as_ptr()) as *const u8), (438 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d kzalloc err\n\0".as_ptr()) as *const u8), ((b"ipa_imm_cmd_construct_ip_packet_init_ex\0".as_ptr()) as *const u8), (438 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d kzalloc err\n\0".as_ptr()) as *const u8), ((b"ipa_imm_cmd_construct_ip_packet_init_ex\0".as_ptr()) as *const u8), (438 as i32));
                }
            }
        }
        return pyld;
    }
    (*(pyld)).opcode = ipahal_imm_cmd_get_opcode(cmd);
    (*(pyld)).len = (((16u64)) as u16);
    data = (((((&raw mut (*(pyld)).data)) as *mut u8)) as *mut ipa_imm_cmd_hw_ip_packet_init_ex);
    ipa_imm_cmd_hw_ip_packet_init_ex::__bf_set_frag_disable(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex), (((*(packet_init_ex_params)).frag_disable) as u64));
    ipa_imm_cmd_hw_ip_packet_init_ex::__bf_set_filter_disable(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex), (((*(packet_init_ex_params)).filter_disable) as u64));
    ipa_imm_cmd_hw_ip_packet_init_ex::__bf_set_nat_disable(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex), (((*(packet_init_ex_params)).nat_disable) as u64));
    ipa_imm_cmd_hw_ip_packet_init_ex::__bf_set_route_disable(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex), (((*(packet_init_ex_params)).route_disable) as u64));
    ipa_imm_cmd_hw_ip_packet_init_ex::__bf_set_hdr_removal_insertion_disable(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex), (((*(packet_init_ex_params)).hdr_removal_insertion_disable) as u64));
    ipa_imm_cmd_hw_ip_packet_init_ex::__bf_set_cs_disable(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex), (((*(packet_init_ex_params)).cs_disable) as u64));
    ipa_imm_cmd_hw_ip_packet_init_ex::__bf_set_quota_tethering_stats_disable(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex), (((*(packet_init_ex_params)).quota_tethering_stats_disable) as u64));
    ipa_imm_cmd_hw_ip_packet_init_ex::__bf_set_flt_rt_tbl_idx(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex), (((*(packet_init_ex_params)).flt_rt_tbl_idx) as u64));
    ipa_imm_cmd_hw_ip_packet_init_ex::__bf_set_flt_stats_cnt_idx(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex), (((*(packet_init_ex_params)).flt_stats_cnt_idx) as u64));
    ipa_imm_cmd_hw_ip_packet_init_ex::__bf_set_flt_priority(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex), (((*(packet_init_ex_params)).flt_priority) as u64));
    ipa_imm_cmd_hw_ip_packet_init_ex::__bf_set_flt_close_aggr_irq_mod(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex), (((*(packet_init_ex_params)).flt_close_aggr_irq_mod) as u64));
    ipa_imm_cmd_hw_ip_packet_init_ex::__bf_set_flt_rule_id(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex), (((1023 as i32)) as u64));
    ipa_imm_cmd_hw_ip_packet_init_ex::__bf_set_flt_action(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex), (((*(packet_init_ex_params)).flt_action) as u64));
    ipa_imm_cmd_hw_ip_packet_init_ex::__bf_set_flt_pdn_idx(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex), (((*(packet_init_ex_params)).flt_pdn_idx) as u64));
    ipa_imm_cmd_hw_ip_packet_init_ex::__bf_set_flt_set_metadata(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex), (((*(packet_init_ex_params)).flt_set_metadata) as u64));
    ipa_imm_cmd_hw_ip_packet_init_ex::__bf_set_flt_retain_hdr(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex), (((*(packet_init_ex_params)).flt_retain_hdr) as u64));
    ipa_imm_cmd_hw_ip_packet_init_ex::__bf_set_rt_pipe_dest_idx(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex), (((*(packet_init_ex_params)).rt_pipe_dest_idx) as u64));
    ipa_imm_cmd_hw_ip_packet_init_ex::__bf_set_rt_stats_cnt_idx(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex), (((*(packet_init_ex_params)).rt_stats_cnt_idx) as u64));
    ipa_imm_cmd_hw_ip_packet_init_ex::__bf_set_rt_priority(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex), (((*(packet_init_ex_params)).rt_priority) as u64));
    ipa_imm_cmd_hw_ip_packet_init_ex::__bf_set_rt_close_aggr_irq_mod(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex), (((*(packet_init_ex_params)).rt_close_aggr_irq_mod) as u64));
    ipa_imm_cmd_hw_ip_packet_init_ex::__bf_set_rt_rule_id(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex), (((1023 as i32)) as u64));
    ipa_imm_cmd_hw_ip_packet_init_ex::__bf_set_rt_hdr_offset(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex), (((*(packet_init_ex_params)).rt_hdr_offset) as u64));
    ipa_imm_cmd_hw_ip_packet_init_ex::__bf_set_rt_proc_ctx(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex), (((*(packet_init_ex_params)).rt_proc_ctx) as u64));
    ipa_imm_cmd_hw_ip_packet_init_ex::__bf_set_rt_retain_hdr(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex), (((*(packet_init_ex_params)).rt_retain_hdr) as u64));
    ipa_imm_cmd_hw_ip_packet_init_ex::__bf_set_rt_system(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex), (((*(packet_init_ex_params)).rt_system) as u64));
    return pyld;
}

// source line 482
unsafe extern "C" fn ipa_imm_cmd_construct_ip_packet_init_ex_v5_5(mut cmd: u32, mut params: *const core::ffi::c_void, mut is_atomic_ctx: bool) -> *mut ipahal_imm_cmd_pyld {
    let mut pyld: *mut ipahal_imm_cmd_pyld = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_imm_cmd_pyld);
    let mut data: *mut ipa_imm_cmd_hw_ip_packet_init_ex_v5_5 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_imm_cmd_hw_ip_packet_init_ex_v5_5);
    let mut packet_init_ex_params: *mut ipahal_imm_cmd_ip_packet_init_ex = ((params) as *mut ipahal_imm_cmd_ip_packet_init_ex);
    pyld = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((28 as u64), (if (((is_atomic_ctx) as i32)) != 0 { (2080 as u32) } else { (3264 as u32) }), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((28 as u64), (if (((is_atomic_ctx) as i32)) != 0 { (2080 as u32) } else { (3264 as u32) }), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipahal_imm_cmd_pyld);
    if core::hint::unlikely((!(!(pyld).is_null()))) {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d kzalloc err\n\0".as_ptr()) as *const u8), ((b"ipa_imm_cmd_construct_ip_packet_init_ex_v5_5\0".as_ptr()) as *const u8), (492 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d kzalloc err\n\0".as_ptr()) as *const u8), ((b"ipa_imm_cmd_construct_ip_packet_init_ex_v5_5\0".as_ptr()) as *const u8), (492 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d kzalloc err\n\0".as_ptr()) as *const u8), ((b"ipa_imm_cmd_construct_ip_packet_init_ex_v5_5\0".as_ptr()) as *const u8), (492 as i32));
                }
            }
        }
        return pyld;
    }
    (*(pyld)).opcode = ipahal_imm_cmd_get_opcode(cmd);
    (*(pyld)).len = (((24u64)) as u16);
    data = (((((&raw mut (*(pyld)).data)) as *mut u8)) as *mut ipa_imm_cmd_hw_ip_packet_init_ex_v5_5);
    ipa_imm_cmd_hw_ip_packet_init_ex_v5_5::__bf_set_frag_disable(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex_v5_5), (((*(packet_init_ex_params)).frag_disable) as u64));
    ipa_imm_cmd_hw_ip_packet_init_ex_v5_5::__bf_set_filter_disable(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex_v5_5), (((*(packet_init_ex_params)).filter_disable) as u64));
    ipa_imm_cmd_hw_ip_packet_init_ex_v5_5::__bf_set_nat_disable(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex_v5_5), (((*(packet_init_ex_params)).nat_disable) as u64));
    ipa_imm_cmd_hw_ip_packet_init_ex_v5_5::__bf_set_route_disable(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex_v5_5), (((*(packet_init_ex_params)).route_disable) as u64));
    ipa_imm_cmd_hw_ip_packet_init_ex_v5_5::__bf_set_hdr_removal_insertion_disable(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex_v5_5), (((*(packet_init_ex_params)).hdr_removal_insertion_disable) as u64));
    ipa_imm_cmd_hw_ip_packet_init_ex_v5_5::__bf_set_cs_disable(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex_v5_5), (((*(packet_init_ex_params)).cs_disable) as u64));
    ipa_imm_cmd_hw_ip_packet_init_ex_v5_5::__bf_set_quota_tethering_stats_disable(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex_v5_5), (((*(packet_init_ex_params)).quota_tethering_stats_disable) as u64));
    ipa_imm_cmd_hw_ip_packet_init_ex_v5_5::__bf_set_dpl_disable(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex_v5_5), (((*(packet_init_ex_params)).dpl_disable) as u64));
    ipa_imm_cmd_hw_ip_packet_init_ex_v5_5::__bf_set_flt_rt_tbl_idx(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex_v5_5), (((*(packet_init_ex_params)).flt_rt_tbl_idx) as u64));
    ipa_imm_cmd_hw_ip_packet_init_ex_v5_5::__bf_set_flt_stats_cnt_idx(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex_v5_5), (((*(packet_init_ex_params)).flt_stats_cnt_idx) as u64));
    ipa_imm_cmd_hw_ip_packet_init_ex_v5_5::__bf_set_flt_priority(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex_v5_5), (((*(packet_init_ex_params)).flt_priority) as u64));
    ipa_imm_cmd_hw_ip_packet_init_ex_v5_5::__bf_set_flt_ext_hdr(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex_v5_5), (((*(packet_init_ex_params)).flt_ext_hdr) as u64));
    ipa_imm_cmd_hw_ip_packet_init_ex_v5_5::__bf_set_flt_close_aggr_irq_mod(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex_v5_5), (((*(packet_init_ex_params)).flt_close_aggr_irq_mod) as u64));
    ipa_imm_cmd_hw_ip_packet_init_ex_v5_5::__bf_set_flt_rule_id(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex_v5_5), (((1023 as i32)) as u64));
    ipa_imm_cmd_hw_ip_packet_init_ex_v5_5::__bf_set_flt_action(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex_v5_5), (((*(packet_init_ex_params)).flt_action) as u64));
    ipa_imm_cmd_hw_ip_packet_init_ex_v5_5::__bf_set_flt_pdn_idx(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex_v5_5), (((*(packet_init_ex_params)).flt_pdn_idx) as u64));
    ipa_imm_cmd_hw_ip_packet_init_ex_v5_5::__bf_set_flt_set_metadata(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex_v5_5), (((*(packet_init_ex_params)).flt_set_metadata) as u64));
    ipa_imm_cmd_hw_ip_packet_init_ex_v5_5::__bf_set_flt_retain_hdr(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex_v5_5), (((*(packet_init_ex_params)).flt_retain_hdr) as u64));
    ipa_imm_cmd_hw_ip_packet_init_ex_v5_5::__bf_set_flt_ttl(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex_v5_5), (((*(packet_init_ex_params)).flt_ttl) as u64));
    ipa_imm_cmd_hw_ip_packet_init_ex_v5_5::__bf_set_flt_qos_class(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex_v5_5), (((*(packet_init_ex_params)).flt_qos_class) as u64));
    ipa_imm_cmd_hw_ip_packet_init_ex_v5_5::__bf_set_rt_pipe_dest_idx(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex_v5_5), (((*(packet_init_ex_params)).rt_pipe_dest_idx) as u64));
    ipa_imm_cmd_hw_ip_packet_init_ex_v5_5::__bf_set_rt_stats_cnt_idx(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex_v5_5), (((*(packet_init_ex_params)).rt_stats_cnt_idx) as u64));
    ipa_imm_cmd_hw_ip_packet_init_ex_v5_5::__bf_set_rt_priority(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex_v5_5), (((*(packet_init_ex_params)).rt_priority) as u64));
    ipa_imm_cmd_hw_ip_packet_init_ex_v5_5::__bf_set_rt_ext_hdr(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex_v5_5), (((*(packet_init_ex_params)).rt_ext_hdr) as u64));
    ipa_imm_cmd_hw_ip_packet_init_ex_v5_5::__bf_set_rt_close_aggr_irq_mod(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex_v5_5), (((*(packet_init_ex_params)).rt_close_aggr_irq_mod) as u64));
    ipa_imm_cmd_hw_ip_packet_init_ex_v5_5::__bf_set_rt_rule_id(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex_v5_5), (((1023 as i32)) as u64));
    ipa_imm_cmd_hw_ip_packet_init_ex_v5_5::__bf_set_rt_hdr_offset(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex_v5_5), (((*(packet_init_ex_params)).rt_hdr_offset) as u64));
    ipa_imm_cmd_hw_ip_packet_init_ex_v5_5::__bf_set_rt_proc_ctx(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex_v5_5), (((*(packet_init_ex_params)).rt_proc_ctx) as u64));
    ipa_imm_cmd_hw_ip_packet_init_ex_v5_5::__bf_set_rt_retain_hdr(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex_v5_5), (((*(packet_init_ex_params)).rt_retain_hdr) as u64));
    ipa_imm_cmd_hw_ip_packet_init_ex_v5_5::__bf_set_rt_system(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex_v5_5), (((*(packet_init_ex_params)).rt_system) as u64));
    ipa_imm_cmd_hw_ip_packet_init_ex_v5_5::__bf_set_rt_ttl(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex_v5_5), (((*(packet_init_ex_params)).rt_ttl) as u64));
    ipa_imm_cmd_hw_ip_packet_init_ex_v5_5::__bf_set_rt_qos_class(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex_v5_5), (((*(packet_init_ex_params)).rt_qos_class) as u64));
    ipa_imm_cmd_hw_ip_packet_init_ex_v5_5::__bf_set_rt_skip_ingress(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex_v5_5), (((*(packet_init_ex_params)).rt_skip_ingress) as u64));
    return pyld;
}

// source line 543
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_imm_cmd_modify_ip_packet_init_ex(mut cmd: u32, mut cmd_data: *const core::ffi::c_void, mut params: *const core::ffi::c_void, mut params_mask: *const core::ffi::c_void) -> i32 {
    let mut data: *mut ipa_imm_cmd_hw_ip_packet_init_ex = ((cmd_data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex);
    let mut mask: *mut ipahal_imm_cmd_ip_packet_init_ex = ((params_mask) as *mut ipahal_imm_cmd_ip_packet_init_ex);
    let mut prms: *mut ipahal_imm_cmd_ip_packet_init_ex = ((params) as *mut ipahal_imm_cmd_ip_packet_init_ex);
    if (*(mask)).frag_disable {
        ipa_imm_cmd_hw_ip_packet_init_ex::__bf_set_frag_disable(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex), (((*(prms)).frag_disable) as u64));
    }
    if (*(mask)).filter_disable {
        ipa_imm_cmd_hw_ip_packet_init_ex::__bf_set_filter_disable(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex), (((*(prms)).filter_disable) as u64));
    }
    if (*(mask)).nat_disable {
        ipa_imm_cmd_hw_ip_packet_init_ex::__bf_set_nat_disable(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex), (((*(prms)).nat_disable) as u64));
    }
    if (*(mask)).route_disable {
        ipa_imm_cmd_hw_ip_packet_init_ex::__bf_set_route_disable(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex), (((*(prms)).route_disable) as u64));
    }
    if (*(mask)).hdr_removal_insertion_disable {
        ipa_imm_cmd_hw_ip_packet_init_ex::__bf_set_hdr_removal_insertion_disable(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex), (((*(prms)).hdr_removal_insertion_disable) as u64));
    }
    if (*(mask)).cs_disable {
        ipa_imm_cmd_hw_ip_packet_init_ex::__bf_set_cs_disable(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex), (((*(prms)).cs_disable) as u64));
    }
    if (*(mask)).quota_tethering_stats_disable {
        ipa_imm_cmd_hw_ip_packet_init_ex::__bf_set_quota_tethering_stats_disable(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex), (((*(prms)).quota_tethering_stats_disable) as u64));
    }
    if ((*(mask)).flt_rt_tbl_idx) != 0 {
        ipa_imm_cmd_hw_ip_packet_init_ex::__bf_set_flt_rt_tbl_idx(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex), (((*(prms)).flt_rt_tbl_idx) as u64));
    }
    if ((*(mask)).flt_stats_cnt_idx) != 0 {
        ipa_imm_cmd_hw_ip_packet_init_ex::__bf_set_flt_stats_cnt_idx(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex), (((*(prms)).flt_stats_cnt_idx) as u64));
    }
    if ((*(mask)).flt_priority) != 0 {
        ipa_imm_cmd_hw_ip_packet_init_ex::__bf_set_flt_priority(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex), (((*(prms)).flt_priority) as u64));
    }
    if (*(mask)).flt_close_aggr_irq_mod {
        ipa_imm_cmd_hw_ip_packet_init_ex::__bf_set_flt_close_aggr_irq_mod(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex), (((*(prms)).flt_close_aggr_irq_mod) as u64));
    }
    if ((*(mask)).flt_action) != 0 {
        ipa_imm_cmd_hw_ip_packet_init_ex::__bf_set_flt_action(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex), (((*(prms)).flt_action) as u64));
    }
    if ((*(mask)).flt_pdn_idx) != 0 {
        ipa_imm_cmd_hw_ip_packet_init_ex::__bf_set_flt_pdn_idx(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex), (((*(prms)).flt_pdn_idx) as u64));
    }
    if (*(mask)).flt_set_metadata {
        ipa_imm_cmd_hw_ip_packet_init_ex::__bf_set_flt_set_metadata(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex), (((*(prms)).flt_set_metadata) as u64));
    }
    if (*(mask)).flt_retain_hdr {
        ipa_imm_cmd_hw_ip_packet_init_ex::__bf_set_flt_retain_hdr(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex), (((*(prms)).flt_retain_hdr) as u64));
    }
    if ((*(mask)).rt_pipe_dest_idx) != 0 {
        ipa_imm_cmd_hw_ip_packet_init_ex::__bf_set_rt_pipe_dest_idx(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex), (((*(prms)).rt_pipe_dest_idx) as u64));
    }
    if ((*(mask)).rt_stats_cnt_idx) != 0 {
        ipa_imm_cmd_hw_ip_packet_init_ex::__bf_set_rt_stats_cnt_idx(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex), (((*(prms)).rt_stats_cnt_idx) as u64));
    }
    if ((*(mask)).rt_priority) != 0 {
        ipa_imm_cmd_hw_ip_packet_init_ex::__bf_set_rt_priority(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex), (((*(prms)).rt_priority) as u64));
    }
    if (*(mask)).rt_close_aggr_irq_mod {
        ipa_imm_cmd_hw_ip_packet_init_ex::__bf_set_rt_close_aggr_irq_mod(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex), (((*(prms)).rt_close_aggr_irq_mod) as u64));
    }
    if ((*(mask)).rt_hdr_offset) != 0 {
        ipa_imm_cmd_hw_ip_packet_init_ex::__bf_set_rt_hdr_offset(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex), (((*(prms)).rt_hdr_offset) as u64));
    }
    if (*(mask)).rt_proc_ctx {
        ipa_imm_cmd_hw_ip_packet_init_ex::__bf_set_rt_proc_ctx(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex), (((*(prms)).rt_proc_ctx) as u64));
    }
    if (*(mask)).rt_retain_hdr {
        ipa_imm_cmd_hw_ip_packet_init_ex::__bf_set_rt_retain_hdr(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex), (((*(prms)).rt_retain_hdr) as u64));
    }
    if (*(mask)).rt_system {
        ipa_imm_cmd_hw_ip_packet_init_ex::__bf_set_rt_system(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex), (((*(prms)).rt_system) as u64));
    }
    return (0 as i32);
}

// source line 583
unsafe extern "C" fn ipa_imm_cmd_modify_ip_packet_init_ex_v5_5(mut cmd: u32, mut cmd_data: *const core::ffi::c_void, mut params: *const core::ffi::c_void, mut params_mask: *const core::ffi::c_void) -> i32 {
    let mut data: *mut ipa_imm_cmd_hw_ip_packet_init_ex_v5_5 = ((cmd_data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex_v5_5);
    let mut mask: *mut ipahal_imm_cmd_ip_packet_init_ex = ((params_mask) as *mut ipahal_imm_cmd_ip_packet_init_ex);
    let mut prms: *mut ipahal_imm_cmd_ip_packet_init_ex = ((params) as *mut ipahal_imm_cmd_ip_packet_init_ex);
    if (*(mask)).frag_disable {
        ipa_imm_cmd_hw_ip_packet_init_ex_v5_5::__bf_set_frag_disable(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex_v5_5), (((*(prms)).frag_disable) as u64));
    }
    if (*(mask)).filter_disable {
        ipa_imm_cmd_hw_ip_packet_init_ex_v5_5::__bf_set_filter_disable(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex_v5_5), (((*(prms)).filter_disable) as u64));
    }
    if (*(mask)).nat_disable {
        ipa_imm_cmd_hw_ip_packet_init_ex_v5_5::__bf_set_nat_disable(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex_v5_5), (((*(prms)).nat_disable) as u64));
    }
    if (*(mask)).route_disable {
        ipa_imm_cmd_hw_ip_packet_init_ex_v5_5::__bf_set_route_disable(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex_v5_5), (((*(prms)).route_disable) as u64));
    }
    if (*(mask)).hdr_removal_insertion_disable {
        ipa_imm_cmd_hw_ip_packet_init_ex_v5_5::__bf_set_hdr_removal_insertion_disable(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex_v5_5), (((*(prms)).hdr_removal_insertion_disable) as u64));
    }
    if (*(mask)).cs_disable {
        ipa_imm_cmd_hw_ip_packet_init_ex_v5_5::__bf_set_cs_disable(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex_v5_5), (((*(prms)).cs_disable) as u64));
    }
    if (*(mask)).quota_tethering_stats_disable {
        ipa_imm_cmd_hw_ip_packet_init_ex_v5_5::__bf_set_quota_tethering_stats_disable(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex_v5_5), (((*(prms)).quota_tethering_stats_disable) as u64));
    }
    if (*(mask)).dpl_disable {
        ipa_imm_cmd_hw_ip_packet_init_ex_v5_5::__bf_set_dpl_disable(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex_v5_5), (((*(prms)).dpl_disable) as u64));
    }
    if ((*(mask)).flt_rt_tbl_idx) != 0 {
        ipa_imm_cmd_hw_ip_packet_init_ex_v5_5::__bf_set_flt_rt_tbl_idx(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex_v5_5), (((*(prms)).flt_rt_tbl_idx) as u64));
    }
    if ((*(mask)).flt_stats_cnt_idx) != 0 {
        ipa_imm_cmd_hw_ip_packet_init_ex_v5_5::__bf_set_flt_stats_cnt_idx(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex_v5_5), (((*(prms)).flt_stats_cnt_idx) as u64));
    }
    if ((*(mask)).flt_priority) != 0 {
        ipa_imm_cmd_hw_ip_packet_init_ex_v5_5::__bf_set_flt_priority(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex_v5_5), (((*(prms)).flt_priority) as u64));
    }
    if (*(mask)).flt_close_aggr_irq_mod {
        ipa_imm_cmd_hw_ip_packet_init_ex_v5_5::__bf_set_flt_close_aggr_irq_mod(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex_v5_5), (((*(prms)).flt_close_aggr_irq_mod) as u64));
    }
    if ((*(mask)).flt_action) != 0 {
        ipa_imm_cmd_hw_ip_packet_init_ex_v5_5::__bf_set_flt_action(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex_v5_5), (((*(prms)).flt_action) as u64));
    }
    if ((*(mask)).flt_pdn_idx) != 0 {
        ipa_imm_cmd_hw_ip_packet_init_ex_v5_5::__bf_set_flt_pdn_idx(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex_v5_5), (((*(prms)).flt_pdn_idx) as u64));
    }
    if (*(mask)).flt_set_metadata {
        ipa_imm_cmd_hw_ip_packet_init_ex_v5_5::__bf_set_flt_set_metadata(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex_v5_5), (((*(prms)).flt_set_metadata) as u64));
    }
    if (*(mask)).flt_retain_hdr {
        ipa_imm_cmd_hw_ip_packet_init_ex_v5_5::__bf_set_flt_retain_hdr(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex_v5_5), (((*(prms)).flt_retain_hdr) as u64));
    }
    if ((*(mask)).rt_pipe_dest_idx) != 0 {
        ipa_imm_cmd_hw_ip_packet_init_ex_v5_5::__bf_set_rt_pipe_dest_idx(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex_v5_5), (((*(prms)).rt_pipe_dest_idx) as u64));
    }
    if ((*(mask)).rt_stats_cnt_idx) != 0 {
        ipa_imm_cmd_hw_ip_packet_init_ex_v5_5::__bf_set_rt_stats_cnt_idx(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex_v5_5), (((*(prms)).rt_stats_cnt_idx) as u64));
    }
    if ((*(mask)).rt_priority) != 0 {
        ipa_imm_cmd_hw_ip_packet_init_ex_v5_5::__bf_set_rt_priority(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex_v5_5), (((*(prms)).rt_priority) as u64));
    }
    if (*(mask)).rt_close_aggr_irq_mod {
        ipa_imm_cmd_hw_ip_packet_init_ex_v5_5::__bf_set_rt_close_aggr_irq_mod(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex_v5_5), (((*(prms)).rt_close_aggr_irq_mod) as u64));
    }
    if ((*(mask)).rt_hdr_offset) != 0 {
        ipa_imm_cmd_hw_ip_packet_init_ex_v5_5::__bf_set_rt_hdr_offset(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex_v5_5), (((*(prms)).rt_hdr_offset) as u64));
    }
    if (*(mask)).rt_proc_ctx {
        ipa_imm_cmd_hw_ip_packet_init_ex_v5_5::__bf_set_rt_proc_ctx(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex_v5_5), (((*(prms)).rt_proc_ctx) as u64));
    }
    if (*(mask)).rt_retain_hdr {
        ipa_imm_cmd_hw_ip_packet_init_ex_v5_5::__bf_set_rt_retain_hdr(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex_v5_5), (((*(prms)).rt_retain_hdr) as u64));
    }
    if (*(mask)).rt_system {
        ipa_imm_cmd_hw_ip_packet_init_ex_v5_5::__bf_set_rt_system(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex_v5_5), (((*(prms)).rt_system) as u64));
    }
    if (*(mask)).flt_ext_hdr {
        ipa_imm_cmd_hw_ip_packet_init_ex_v5_5::__bf_set_flt_ext_hdr(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex_v5_5), (((*(prms)).flt_ext_hdr) as u64));
    }
    if (*(mask)).flt_ttl {
        ipa_imm_cmd_hw_ip_packet_init_ex_v5_5::__bf_set_flt_ttl(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex_v5_5), (((*(prms)).flt_ttl) as u64));
    }
    if ((*(mask)).flt_qos_class) != 0 {
        ipa_imm_cmd_hw_ip_packet_init_ex_v5_5::__bf_set_flt_qos_class(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex_v5_5), (((*(prms)).flt_qos_class) as u64));
    }
    if (*(mask)).rt_ext_hdr {
        ipa_imm_cmd_hw_ip_packet_init_ex_v5_5::__bf_set_rt_ext_hdr(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex_v5_5), (((*(prms)).rt_ext_hdr) as u64));
    }
    if (*(mask)).rt_ttl {
        ipa_imm_cmd_hw_ip_packet_init_ex_v5_5::__bf_set_rt_ttl(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex_v5_5), (((*(prms)).rt_ttl) as u64));
    }
    if ((*(mask)).rt_qos_class) != 0 {
        ipa_imm_cmd_hw_ip_packet_init_ex_v5_5::__bf_set_rt_qos_class(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex_v5_5), (((*(prms)).rt_qos_class) as u64));
    }
    if (*(mask)).rt_skip_ingress {
        ipa_imm_cmd_hw_ip_packet_init_ex_v5_5::__bf_set_rt_skip_ingress(((data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex_v5_5), (((*(prms)).rt_skip_ingress) as u64));
    }
    return (0 as i32);
}

// source line 630
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_imm_cmd_modify_ip_packet_init_ex_dest_pipe_v5_5(mut cmd_data: *const core::ffi::c_void, mut pipe_dest_idx: u64) {
    ipa_imm_cmd_hw_ip_packet_init_ex_v5_5::__bf_set_rt_pipe_dest_idx(((((cmd_data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex_v5_5)) as *mut ipa_imm_cmd_hw_ip_packet_init_ex_v5_5), pipe_dest_idx);
}

// source line 638
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_imm_cmd_modify_ip_packet_init_ex_dest_pipe(mut cmd_data: *const core::ffi::c_void, mut pipe_dest_idx: u64) {
    if (((*(ipahal_ctx)).hw_type) >= ((((24 as i32)) as u32))) {
        ipa_imm_cmd_modify_ip_packet_init_ex_dest_pipe_v5_5(cmd_data, pipe_dest_idx);
        return;
    } else {
        ipa_imm_cmd_hw_ip_packet_init_ex::__bf_set_rt_pipe_dest_idx(((((cmd_data) as *mut ipa_imm_cmd_hw_ip_packet_init_ex)) as *mut ipa_imm_cmd_hw_ip_packet_init_ex), pipe_dest_idx);
    }
}

// source line 650
unsafe extern "C" fn ipa_imm_cmd_construct_nat_dma(mut cmd: u32, mut params: *const core::ffi::c_void, mut is_atomic_ctx: bool) -> *mut ipahal_imm_cmd_pyld {
    let mut pyld: *mut ipahal_imm_cmd_pyld = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_imm_cmd_pyld);
    let mut data: *mut ipa_imm_cmd_hw_nat_dma = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_imm_cmd_hw_nat_dma);
    let mut nat_params: *mut ipahal_imm_cmd_table_dma = ((params) as *mut ipahal_imm_cmd_table_dma);
    pyld = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((12 as u64), (if (((is_atomic_ctx) as i32)) != 0 { (2080 as u32) } else { (3264 as u32) }), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((12 as u64), (if (((is_atomic_ctx) as i32)) != 0 { (2080 as u32) } else { (3264 as u32) }), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipahal_imm_cmd_pyld);
    if core::hint::unlikely((!(!(pyld).is_null()))) {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d kzalloc err\n\0".as_ptr()) as *const u8), ((b"ipa_imm_cmd_construct_nat_dma\0".as_ptr()) as *const u8), (660 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d kzalloc err\n\0".as_ptr()) as *const u8), ((b"ipa_imm_cmd_construct_nat_dma\0".as_ptr()) as *const u8), (660 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d kzalloc err\n\0".as_ptr()) as *const u8), ((b"ipa_imm_cmd_construct_nat_dma\0".as_ptr()) as *const u8), (660 as i32));
                }
            }
        }
        return pyld;
    }
    (*(pyld)).opcode = ipahal_imm_cmd_get_opcode(cmd);
    (*(pyld)).len = (((8u64)) as u16);
    data = (((((&raw mut (*(pyld)).data)) as *mut u8)) as *mut ipa_imm_cmd_hw_nat_dma);
    ipa_imm_cmd_hw_nat_dma::__bf_set_table_index(((data) as *mut ipa_imm_cmd_hw_nat_dma), (((*(nat_params)).table_index) as u64));
    ipa_imm_cmd_hw_nat_dma::__bf_set_base_addr(((data) as *mut ipa_imm_cmd_hw_nat_dma), (((*(nat_params)).base_addr) as u64));
    ipa_imm_cmd_hw_nat_dma::__bf_set_offset(((data) as *mut ipa_imm_cmd_hw_nat_dma), (((*(nat_params)).offset) as u64));
    ipa_imm_cmd_hw_nat_dma::__bf_set_data(((data) as *mut ipa_imm_cmd_hw_nat_dma), (((*(nat_params)).data) as u64));
    return pyld;
}

// source line 675
unsafe extern "C" fn ipa_imm_cmd_construct_table_dma_ipav4(mut cmd: u32, mut params: *const core::ffi::c_void, mut is_atomic_ctx: bool) -> *mut ipahal_imm_cmd_pyld {
    let mut pyld: *mut ipahal_imm_cmd_pyld = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_imm_cmd_pyld);
    let mut data: *mut ipa_imm_cmd_hw_table_dma_ipav4 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_imm_cmd_hw_table_dma_ipav4);
    let mut nat_params: *mut ipahal_imm_cmd_table_dma = ((params) as *mut ipahal_imm_cmd_table_dma);
    pyld = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((12 as u64), (if (((is_atomic_ctx) as i32)) != 0 { (2080 as u32) } else { (3264 as u32) }), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((12 as u64), (if (((is_atomic_ctx) as i32)) != 0 { (2080 as u32) } else { (3264 as u32) }), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipahal_imm_cmd_pyld);
    if core::hint::unlikely((!(!(pyld).is_null()))) {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d kzalloc err\n\0".as_ptr()) as *const u8), ((b"ipa_imm_cmd_construct_table_dma_ipav4\0".as_ptr()) as *const u8), (685 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d kzalloc err\n\0".as_ptr()) as *const u8), ((b"ipa_imm_cmd_construct_table_dma_ipav4\0".as_ptr()) as *const u8), (685 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d kzalloc err\n\0".as_ptr()) as *const u8), ((b"ipa_imm_cmd_construct_table_dma_ipav4\0".as_ptr()) as *const u8), (685 as i32));
                }
            }
        }
        return pyld;
    }
    (*(pyld)).opcode = ipahal_imm_cmd_get_opcode(cmd);
    (*(pyld)).len = (((8u64)) as u16);
    data = (((((&raw mut (*(pyld)).data)) as *mut u8)) as *mut ipa_imm_cmd_hw_table_dma_ipav4);
    ipa_imm_cmd_hw_table_dma_ipav4::__bf_set_table_index(((data) as *mut ipa_imm_cmd_hw_table_dma_ipav4), (((*(nat_params)).table_index) as u64));
    ipa_imm_cmd_hw_table_dma_ipav4::__bf_set_base_addr(((data) as *mut ipa_imm_cmd_hw_table_dma_ipav4), (((*(nat_params)).base_addr) as u64));
    ipa_imm_cmd_hw_table_dma_ipav4::__bf_set_offset(((data) as *mut ipa_imm_cmd_hw_table_dma_ipav4), (((*(nat_params)).offset) as u64));
    ipa_imm_cmd_hw_table_dma_ipav4::__bf_set_data(((data) as *mut ipa_imm_cmd_hw_table_dma_ipav4), (((*(nat_params)).data) as u64));
    return pyld;
}

// source line 700
unsafe extern "C" fn ipa_imm_cmd_construct_hdr_init_system(mut cmd: u32, mut params: *const core::ffi::c_void, mut is_atomic_ctx: bool) -> *mut ipahal_imm_cmd_pyld {
    let mut pyld: *mut ipahal_imm_cmd_pyld = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_imm_cmd_pyld);
    let mut data: *mut ipa_imm_cmd_hw_hdr_init_system = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_imm_cmd_hw_hdr_init_system);
    let mut syshdr_params: *mut ipahal_imm_cmd_hdr_init_system = ((params) as *mut ipahal_imm_cmd_hdr_init_system);
    pyld = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((12 as u64), (if (((is_atomic_ctx) as i32)) != 0 { (2080 as u32) } else { (3264 as u32) }), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((12 as u64), (if (((is_atomic_ctx) as i32)) != 0 { (2080 as u32) } else { (3264 as u32) }), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipahal_imm_cmd_pyld);
    if core::hint::unlikely((!(!(pyld).is_null()))) {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d kzalloc err\n\0".as_ptr()) as *const u8), ((b"ipa_imm_cmd_construct_hdr_init_system\0".as_ptr()) as *const u8), (710 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d kzalloc err\n\0".as_ptr()) as *const u8), ((b"ipa_imm_cmd_construct_hdr_init_system\0".as_ptr()) as *const u8), (710 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d kzalloc err\n\0".as_ptr()) as *const u8), ((b"ipa_imm_cmd_construct_hdr_init_system\0".as_ptr()) as *const u8), (710 as i32));
                }
            }
        }
        return pyld;
    }
    (*(pyld)).opcode = ipahal_imm_cmd_get_opcode(cmd);
    (*(pyld)).len = (((8u64)) as u16);
    data = (((((&raw mut (*(pyld)).data)) as *mut u8)) as *mut ipa_imm_cmd_hw_hdr_init_system);
    ipa_imm_cmd_hw_hdr_init_system::__bf_set_hdr_table_addr(((data) as *mut ipa_imm_cmd_hw_hdr_init_system), (*(syshdr_params)).hdr_table_addr);
    return pyld;
}

// source line 722
unsafe extern "C" fn ipa_imm_cmd_construct_hdr_init_local(mut cmd: u32, mut params: *const core::ffi::c_void, mut is_atomic_ctx: bool) -> *mut ipahal_imm_cmd_pyld {
    let mut pyld: *mut ipahal_imm_cmd_pyld = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_imm_cmd_pyld);
    let mut data: *mut ipa_imm_cmd_hw_hdr_init_local = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_imm_cmd_hw_hdr_init_local);
    let mut lclhdr_params: *mut ipahal_imm_cmd_hdr_init_local = ((params) as *mut ipahal_imm_cmd_hdr_init_local);
    pyld = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((20 as u64), (if (((is_atomic_ctx) as i32)) != 0 { (2080 as u32) } else { (3264 as u32) }), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((20 as u64), (if (((is_atomic_ctx) as i32)) != 0 { (2080 as u32) } else { (3264 as u32) }), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipahal_imm_cmd_pyld);
    if core::hint::unlikely((!(!(pyld).is_null()))) {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d kzalloc err\n\0".as_ptr()) as *const u8), ((b"ipa_imm_cmd_construct_hdr_init_local\0".as_ptr()) as *const u8), (732 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d kzalloc err\n\0".as_ptr()) as *const u8), ((b"ipa_imm_cmd_construct_hdr_init_local\0".as_ptr()) as *const u8), (732 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d kzalloc err\n\0".as_ptr()) as *const u8), ((b"ipa_imm_cmd_construct_hdr_init_local\0".as_ptr()) as *const u8), (732 as i32));
                }
            }
        }
        return pyld;
    }
    (*(pyld)).opcode = ipahal_imm_cmd_get_opcode(cmd);
    (*(pyld)).len = (((16u64)) as u16);
    data = (((((&raw mut (*(pyld)).data)) as *mut u8)) as *mut ipa_imm_cmd_hw_hdr_init_local);
    if core::hint::unlikely(((((*(lclhdr_params)).size_hdr_table) & ((((!((4095 as i32)))) as u32)))) != 0) {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d Hdr tble size is bigger than 12bit width 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa_imm_cmd_construct_hdr_init_local\0".as_ptr()) as *const u8), (741 as i32), (*(lclhdr_params)).size_hdr_table) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Hdr tble size is bigger than 12bit width 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa_imm_cmd_construct_hdr_init_local\0".as_ptr()) as *const u8), (741 as i32), (*(lclhdr_params)).size_hdr_table);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Hdr tble size is bigger than 12bit width 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa_imm_cmd_construct_hdr_init_local\0".as_ptr()) as *const u8), (741 as i32), (*(lclhdr_params)).size_hdr_table);
                }
            }
        }
        { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipahal_123();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    }
    ipa_imm_cmd_hw_hdr_init_local::__bf_set_hdr_table_addr(((data) as *mut ipa_imm_cmd_hw_hdr_init_local), (*(lclhdr_params)).hdr_table_addr);
    ipa_imm_cmd_hw_hdr_init_local::__bf_set_size_hdr_table(((data) as *mut ipa_imm_cmd_hw_hdr_init_local), (((*(lclhdr_params)).size_hdr_table) as u64));
    ipa_imm_cmd_hw_hdr_init_local::__bf_set_hdr_addr(((data) as *mut ipa_imm_cmd_hw_hdr_init_local), (((*(lclhdr_params)).hdr_addr) as u64));
    return pyld;
}

// source line 751
unsafe extern "C" fn ipa_imm_cmd_construct_ip_v6_routing_init(mut cmd: u32, mut params: *const core::ffi::c_void, mut is_atomic_ctx: bool) -> *mut ipahal_imm_cmd_pyld {
    let mut pyld: *mut ipahal_imm_cmd_pyld = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_imm_cmd_pyld);
    let mut data: *mut ipa_imm_cmd_hw_ip_v6_routing_init = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_imm_cmd_hw_ip_v6_routing_init);
    let mut rt6_params: *mut ipahal_imm_cmd_ip_v6_routing_init = ((params) as *mut ipahal_imm_cmd_ip_v6_routing_init);
    pyld = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((28 as u64), (if (((is_atomic_ctx) as i32)) != 0 { (2080 as u32) } else { (3264 as u32) }), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((28 as u64), (if (((is_atomic_ctx) as i32)) != 0 { (2080 as u32) } else { (3264 as u32) }), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipahal_imm_cmd_pyld);
    if core::hint::unlikely((!(!(pyld).is_null()))) {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d kzalloc err\n\0".as_ptr()) as *const u8), ((b"ipa_imm_cmd_construct_ip_v6_routing_init\0".as_ptr()) as *const u8), (761 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d kzalloc err\n\0".as_ptr()) as *const u8), ((b"ipa_imm_cmd_construct_ip_v6_routing_init\0".as_ptr()) as *const u8), (761 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d kzalloc err\n\0".as_ptr()) as *const u8), ((b"ipa_imm_cmd_construct_ip_v6_routing_init\0".as_ptr()) as *const u8), (761 as i32));
                }
            }
        }
        return pyld;
    }
    (*(pyld)).opcode = ipahal_imm_cmd_get_opcode(cmd);
    (*(pyld)).len = (((24u64)) as u16);
    data = (((((&raw mut (*(pyld)).data)) as *mut u8)) as *mut ipa_imm_cmd_hw_ip_v6_routing_init);
    ipa_imm_cmd_hw_ip_v6_routing_init::__bf_set_hash_rules_addr(((data) as *mut ipa_imm_cmd_hw_ip_v6_routing_init), (*(rt6_params)).hash_rules_addr);
    ipa_imm_cmd_hw_ip_v6_routing_init::__bf_set_hash_rules_size(((data) as *mut ipa_imm_cmd_hw_ip_v6_routing_init), (((*(rt6_params)).hash_rules_size) as u64));
    ipa_imm_cmd_hw_ip_v6_routing_init::__bf_set_hash_local_addr(((data) as *mut ipa_imm_cmd_hw_ip_v6_routing_init), (((*(rt6_params)).hash_local_addr) as u64));
    ipa_imm_cmd_hw_ip_v6_routing_init::__bf_set_nhash_rules_addr(((data) as *mut ipa_imm_cmd_hw_ip_v6_routing_init), (*(rt6_params)).nhash_rules_addr);
    ipa_imm_cmd_hw_ip_v6_routing_init::__bf_set_nhash_rules_size(((data) as *mut ipa_imm_cmd_hw_ip_v6_routing_init), (((*(rt6_params)).nhash_rules_size) as u64));
    ipa_imm_cmd_hw_ip_v6_routing_init::__bf_set_nhash_local_addr(((data) as *mut ipa_imm_cmd_hw_ip_v6_routing_init), (((*(rt6_params)).nhash_local_addr) as u64));
    return pyld;
}

// source line 778
unsafe extern "C" fn ipa_imm_cmd_construct_ip_v4_routing_init(mut cmd: u32, mut params: *const core::ffi::c_void, mut is_atomic_ctx: bool) -> *mut ipahal_imm_cmd_pyld {
    let mut pyld: *mut ipahal_imm_cmd_pyld = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_imm_cmd_pyld);
    let mut data: *mut ipa_imm_cmd_hw_ip_v4_routing_init = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_imm_cmd_hw_ip_v4_routing_init);
    let mut rt4_params: *mut ipahal_imm_cmd_ip_v4_routing_init = ((params) as *mut ipahal_imm_cmd_ip_v4_routing_init);
    pyld = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((28 as u64), (if (((is_atomic_ctx) as i32)) != 0 { (2080 as u32) } else { (3264 as u32) }), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((28 as u64), (if (((is_atomic_ctx) as i32)) != 0 { (2080 as u32) } else { (3264 as u32) }), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipahal_imm_cmd_pyld);
    if core::hint::unlikely((!(!(pyld).is_null()))) {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d kzalloc err\n\0".as_ptr()) as *const u8), ((b"ipa_imm_cmd_construct_ip_v4_routing_init\0".as_ptr()) as *const u8), (788 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d kzalloc err\n\0".as_ptr()) as *const u8), ((b"ipa_imm_cmd_construct_ip_v4_routing_init\0".as_ptr()) as *const u8), (788 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d kzalloc err\n\0".as_ptr()) as *const u8), ((b"ipa_imm_cmd_construct_ip_v4_routing_init\0".as_ptr()) as *const u8), (788 as i32));
                }
            }
        }
        return pyld;
    }
    (*(pyld)).opcode = ipahal_imm_cmd_get_opcode(cmd);
    (*(pyld)).len = (((24u64)) as u16);
    data = (((((&raw mut (*(pyld)).data)) as *mut u8)) as *mut ipa_imm_cmd_hw_ip_v4_routing_init);
    ipa_imm_cmd_hw_ip_v4_routing_init::__bf_set_hash_rules_addr(((data) as *mut ipa_imm_cmd_hw_ip_v4_routing_init), (*(rt4_params)).hash_rules_addr);
    ipa_imm_cmd_hw_ip_v4_routing_init::__bf_set_hash_rules_size(((data) as *mut ipa_imm_cmd_hw_ip_v4_routing_init), (((*(rt4_params)).hash_rules_size) as u64));
    ipa_imm_cmd_hw_ip_v4_routing_init::__bf_set_hash_local_addr(((data) as *mut ipa_imm_cmd_hw_ip_v4_routing_init), (((*(rt4_params)).hash_local_addr) as u64));
    ipa_imm_cmd_hw_ip_v4_routing_init::__bf_set_nhash_rules_addr(((data) as *mut ipa_imm_cmd_hw_ip_v4_routing_init), (*(rt4_params)).nhash_rules_addr);
    ipa_imm_cmd_hw_ip_v4_routing_init::__bf_set_nhash_rules_size(((data) as *mut ipa_imm_cmd_hw_ip_v4_routing_init), (((*(rt4_params)).nhash_rules_size) as u64));
    ipa_imm_cmd_hw_ip_v4_routing_init::__bf_set_nhash_local_addr(((data) as *mut ipa_imm_cmd_hw_ip_v4_routing_init), (((*(rt4_params)).nhash_local_addr) as u64));
    return pyld;
}

// source line 805
unsafe extern "C" fn ipa_imm_cmd_construct_ip_v4_nat_init(mut cmd: u32, mut params: *const core::ffi::c_void, mut is_atomic_ctx: bool) -> *mut ipahal_imm_cmd_pyld {
    let mut pyld: *mut ipahal_imm_cmd_pyld = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_imm_cmd_pyld);
    let mut data: *mut ipa_imm_cmd_hw_ip_v4_nat_init = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_imm_cmd_hw_ip_v4_nat_init);
    let mut nat4_params: *mut ipahal_imm_cmd_ip_v4_nat_init = ((params) as *mut ipahal_imm_cmd_ip_v4_nat_init);
    pyld = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((44 as u64), (if (((is_atomic_ctx) as i32)) != 0 { (2080 as u32) } else { (3264 as u32) }), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((44 as u64), (if (((is_atomic_ctx) as i32)) != 0 { (2080 as u32) } else { (3264 as u32) }), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipahal_imm_cmd_pyld);
    if core::hint::unlikely((!(!(pyld).is_null()))) {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d kzalloc err\n\0".as_ptr()) as *const u8), ((b"ipa_imm_cmd_construct_ip_v4_nat_init\0".as_ptr()) as *const u8), (815 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d kzalloc err\n\0".as_ptr()) as *const u8), ((b"ipa_imm_cmd_construct_ip_v4_nat_init\0".as_ptr()) as *const u8), (815 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d kzalloc err\n\0".as_ptr()) as *const u8), ((b"ipa_imm_cmd_construct_ip_v4_nat_init\0".as_ptr()) as *const u8), (815 as i32));
                }
            }
        }
        return pyld;
    }
    (*(pyld)).opcode = ipahal_imm_cmd_get_opcode(cmd);
    (*(pyld)).len = (((40u64)) as u16);
    data = (((((&raw mut (*(pyld)).data)) as *mut u8)) as *mut ipa_imm_cmd_hw_ip_v4_nat_init);
    ipa_imm_cmd_hw_ip_v4_nat_init::__bf_set_ipv4_rules_addr(((data) as *mut ipa_imm_cmd_hw_ip_v4_nat_init), ((*(nat4_params)).table_init).base_table_addr);
    ipa_imm_cmd_hw_ip_v4_nat_init::__bf_set_ipv4_expansion_rules_addr(((data) as *mut ipa_imm_cmd_hw_ip_v4_nat_init), ((*(nat4_params)).table_init).expansion_table_addr);
    ipa_imm_cmd_hw_ip_v4_nat_init::__bf_set_index_table_addr(((data) as *mut ipa_imm_cmd_hw_ip_v4_nat_init), (*(nat4_params)).index_table_addr);
    ipa_imm_cmd_hw_ip_v4_nat_init::__bf_set_index_table_expansion_addr(((data) as *mut ipa_imm_cmd_hw_ip_v4_nat_init), (*(nat4_params)).index_table_expansion_addr);
    ipa_imm_cmd_hw_ip_v4_nat_init::__bf_set_table_index(((data) as *mut ipa_imm_cmd_hw_ip_v4_nat_init), ((((*(nat4_params)).table_init).table_index) as u64));
    ipa_imm_cmd_hw_ip_v4_nat_init::__bf_set_ipv4_rules_addr_type(((data) as *mut ipa_imm_cmd_hw_ip_v4_nat_init), (((if (((((*(nat4_params)).table_init).base_table_addr_shared) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) as u64));
    ipa_imm_cmd_hw_ip_v4_nat_init::__bf_set_ipv4_expansion_rules_addr_type(((data) as *mut ipa_imm_cmd_hw_ip_v4_nat_init), (((if (((((*(nat4_params)).table_init).expansion_table_addr_shared) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) as u64));
    ipa_imm_cmd_hw_ip_v4_nat_init::__bf_set_index_table_addr_type(((data) as *mut ipa_imm_cmd_hw_ip_v4_nat_init), (((if ((((*(nat4_params)).index_table_addr_shared) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) as u64));
    ipa_imm_cmd_hw_ip_v4_nat_init::__bf_set_index_table_expansion_addr_type(((data) as *mut ipa_imm_cmd_hw_ip_v4_nat_init), (((if ((((*(nat4_params)).index_table_expansion_addr_shared) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) as u64));
    ipa_imm_cmd_hw_ip_v4_nat_init::__bf_set_size_base_tables(((data) as *mut ipa_imm_cmd_hw_ip_v4_nat_init), ((((*(nat4_params)).table_init).size_base_table) as u64));
    ipa_imm_cmd_hw_ip_v4_nat_init::__bf_set_size_expansion_tables(((data) as *mut ipa_imm_cmd_hw_ip_v4_nat_init), ((((*(nat4_params)).table_init).size_expansion_table) as u64));
    ipa_imm_cmd_hw_ip_v4_nat_init::__bf_set_public_addr_info(((data) as *mut ipa_imm_cmd_hw_ip_v4_nat_init), (((*(nat4_params)).public_addr_info) as u64));
    return pyld;
}

// source line 845
unsafe extern "C" fn ipa_imm_cmd_construct_ip_v6_ct_init(mut cmd: u32, mut params: *const core::ffi::c_void, mut is_atomic_ctx: bool) -> *mut ipahal_imm_cmd_pyld {
    let mut pyld: *mut ipahal_imm_cmd_pyld = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_imm_cmd_pyld);
    let mut data: *mut ipa_imm_cmd_hw_ip_v6_ct_init = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_imm_cmd_hw_ip_v6_ct_init);
    let mut ipv6ct_params: *mut ipahal_imm_cmd_ip_v6_ct_init = ((params) as *mut ipahal_imm_cmd_ip_v6_ct_init);
    pyld = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((28 as u64), (if (((is_atomic_ctx) as i32)) != 0 { (2080 as u32) } else { (3264 as u32) }), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((28 as u64), (if (((is_atomic_ctx) as i32)) != 0 { (2080 as u32) } else { (3264 as u32) }), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipahal_imm_cmd_pyld);
    if core::hint::unlikely((!(!(pyld).is_null()))) {
        return pyld;
    }
    (*(pyld)).opcode = ipahal_imm_cmd_get_opcode(cmd);
    (*(pyld)).len = (((24u64)) as u16);
    data = (((((&raw mut (*(pyld)).data)) as *mut u8)) as *mut ipa_imm_cmd_hw_ip_v6_ct_init);
    ipa_imm_cmd_hw_ip_v6_ct_init::__bf_set_table_addr(((data) as *mut ipa_imm_cmd_hw_ip_v6_ct_init), ((*(ipv6ct_params)).table_init).base_table_addr);
    ipa_imm_cmd_hw_ip_v6_ct_init::__bf_set_expansion_table_addr(((data) as *mut ipa_imm_cmd_hw_ip_v6_ct_init), ((*(ipv6ct_params)).table_init).expansion_table_addr);
    ipa_imm_cmd_hw_ip_v6_ct_init::__bf_set_table_index(((data) as *mut ipa_imm_cmd_hw_ip_v6_ct_init), ((((*(ipv6ct_params)).table_init).table_index) as u64));
    ipa_imm_cmd_hw_ip_v6_ct_init::__bf_set_table_addr_type(((data) as *mut ipa_imm_cmd_hw_ip_v6_ct_init), (((if (((((*(ipv6ct_params)).table_init).base_table_addr_shared) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) as u64));
    ipa_imm_cmd_hw_ip_v6_ct_init::__bf_set_expansion_table_addr_type(((data) as *mut ipa_imm_cmd_hw_ip_v6_ct_init), (((if (((((*(ipv6ct_params)).table_init).expansion_table_addr_shared) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) as u64));
    ipa_imm_cmd_hw_ip_v6_ct_init::__bf_set_size_base_table(((data) as *mut ipa_imm_cmd_hw_ip_v6_ct_init), ((((*(ipv6ct_params)).table_init).size_base_table) as u64));
    ipa_imm_cmd_hw_ip_v6_ct_init::__bf_set_size_expansion_table(((data) as *mut ipa_imm_cmd_hw_ip_v6_ct_init), ((((*(ipv6ct_params)).table_init).size_expansion_table) as u64));
    return pyld;
}

// source line 875
unsafe extern "C" fn ipa_imm_cmd_construct_ip_v6_filter_init(mut cmd: u32, mut params: *const core::ffi::c_void, mut is_atomic_ctx: bool) -> *mut ipahal_imm_cmd_pyld {
    let mut pyld: *mut ipahal_imm_cmd_pyld = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_imm_cmd_pyld);
    let mut data: *mut ipa_imm_cmd_hw_ip_v6_filter_init = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_imm_cmd_hw_ip_v6_filter_init);
    let mut flt6_params: *mut ipahal_imm_cmd_ip_v6_filter_init = ((params) as *mut ipahal_imm_cmd_ip_v6_filter_init);
    pyld = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((28 as u64), (if (((is_atomic_ctx) as i32)) != 0 { (2080 as u32) } else { (3264 as u32) }), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((28 as u64), (if (((is_atomic_ctx) as i32)) != 0 { (2080 as u32) } else { (3264 as u32) }), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipahal_imm_cmd_pyld);
    if core::hint::unlikely((!(!(pyld).is_null()))) {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d kzalloc err\n\0".as_ptr()) as *const u8), ((b"ipa_imm_cmd_construct_ip_v6_filter_init\0".as_ptr()) as *const u8), (885 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d kzalloc err\n\0".as_ptr()) as *const u8), ((b"ipa_imm_cmd_construct_ip_v6_filter_init\0".as_ptr()) as *const u8), (885 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d kzalloc err\n\0".as_ptr()) as *const u8), ((b"ipa_imm_cmd_construct_ip_v6_filter_init\0".as_ptr()) as *const u8), (885 as i32));
                }
            }
        }
        return pyld;
    }
    (*(pyld)).opcode = ipahal_imm_cmd_get_opcode(cmd);
    (*(pyld)).len = (((24u64)) as u16);
    data = (((((&raw mut (*(pyld)).data)) as *mut u8)) as *mut ipa_imm_cmd_hw_ip_v6_filter_init);
    ipa_imm_cmd_hw_ip_v6_filter_init::__bf_set_hash_rules_addr(((data) as *mut ipa_imm_cmd_hw_ip_v6_filter_init), (*(flt6_params)).hash_rules_addr);
    ipa_imm_cmd_hw_ip_v6_filter_init::__bf_set_hash_rules_size(((data) as *mut ipa_imm_cmd_hw_ip_v6_filter_init), (((*(flt6_params)).hash_rules_size) as u64));
    ipa_imm_cmd_hw_ip_v6_filter_init::__bf_set_hash_local_addr(((data) as *mut ipa_imm_cmd_hw_ip_v6_filter_init), (((*(flt6_params)).hash_local_addr) as u64));
    ipa_imm_cmd_hw_ip_v6_filter_init::__bf_set_nhash_rules_addr(((data) as *mut ipa_imm_cmd_hw_ip_v6_filter_init), (*(flt6_params)).nhash_rules_addr);
    ipa_imm_cmd_hw_ip_v6_filter_init::__bf_set_nhash_rules_size(((data) as *mut ipa_imm_cmd_hw_ip_v6_filter_init), (((*(flt6_params)).nhash_rules_size) as u64));
    ipa_imm_cmd_hw_ip_v6_filter_init::__bf_set_nhash_local_addr(((data) as *mut ipa_imm_cmd_hw_ip_v6_filter_init), (((*(flt6_params)).nhash_local_addr) as u64));
    return pyld;
}

// source line 902
unsafe extern "C" fn ipa_imm_cmd_construct_ip_v4_filter_init(mut cmd: u32, mut params: *const core::ffi::c_void, mut is_atomic_ctx: bool) -> *mut ipahal_imm_cmd_pyld {
    let mut pyld: *mut ipahal_imm_cmd_pyld = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_imm_cmd_pyld);
    let mut data: *mut ipa_imm_cmd_hw_ip_v4_filter_init = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_imm_cmd_hw_ip_v4_filter_init);
    let mut flt4_params: *mut ipahal_imm_cmd_ip_v4_filter_init = ((params) as *mut ipahal_imm_cmd_ip_v4_filter_init);
    pyld = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((28 as u64), (if (((is_atomic_ctx) as i32)) != 0 { (2080 as u32) } else { (3264 as u32) }), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((28 as u64), (if (((is_atomic_ctx) as i32)) != 0 { (2080 as u32) } else { (3264 as u32) }), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipahal_imm_cmd_pyld);
    if core::hint::unlikely((!(!(pyld).is_null()))) {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d kzalloc err\n\0".as_ptr()) as *const u8), ((b"ipa_imm_cmd_construct_ip_v4_filter_init\0".as_ptr()) as *const u8), (912 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d kzalloc err\n\0".as_ptr()) as *const u8), ((b"ipa_imm_cmd_construct_ip_v4_filter_init\0".as_ptr()) as *const u8), (912 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d kzalloc err\n\0".as_ptr()) as *const u8), ((b"ipa_imm_cmd_construct_ip_v4_filter_init\0".as_ptr()) as *const u8), (912 as i32));
                }
            }
        }
        return pyld;
    }
    (*(pyld)).opcode = ipahal_imm_cmd_get_opcode(cmd);
    (*(pyld)).len = (((24u64)) as u16);
    data = (((((&raw mut (*(pyld)).data)) as *mut u8)) as *mut ipa_imm_cmd_hw_ip_v4_filter_init);
    ipa_imm_cmd_hw_ip_v4_filter_init::__bf_set_hash_rules_addr(((data) as *mut ipa_imm_cmd_hw_ip_v4_filter_init), (*(flt4_params)).hash_rules_addr);
    ipa_imm_cmd_hw_ip_v4_filter_init::__bf_set_hash_rules_size(((data) as *mut ipa_imm_cmd_hw_ip_v4_filter_init), (((*(flt4_params)).hash_rules_size) as u64));
    ipa_imm_cmd_hw_ip_v4_filter_init::__bf_set_hash_local_addr(((data) as *mut ipa_imm_cmd_hw_ip_v4_filter_init), (((*(flt4_params)).hash_local_addr) as u64));
    ipa_imm_cmd_hw_ip_v4_filter_init::__bf_set_nhash_rules_addr(((data) as *mut ipa_imm_cmd_hw_ip_v4_filter_init), (*(flt4_params)).nhash_rules_addr);
    ipa_imm_cmd_hw_ip_v4_filter_init::__bf_set_nhash_rules_size(((data) as *mut ipa_imm_cmd_hw_ip_v4_filter_init), (((*(flt4_params)).nhash_rules_size) as u64));
    ipa_imm_cmd_hw_ip_v4_filter_init::__bf_set_nhash_local_addr(((data) as *mut ipa_imm_cmd_hw_ip_v4_filter_init), (((*(flt4_params)).nhash_local_addr) as u64));
    return pyld;
}

// source line 929
unsafe extern "C" fn ipa_imm_cmd_construct_dummy(mut cmd: u32, mut params: *const core::ffi::c_void, mut is_atomic_ctx: bool) -> *mut ipahal_imm_cmd_pyld {
    {
        { {
}
_printk(((b"\x013ipahal %s:%d no construct function for IMM_CMD=%s, IPA ver %d\n\0".as_ptr()) as *const u8), ((b"ipa_imm_cmd_construct_dummy\0".as_ptr()) as *const u8), (933 as i32), ipahal_imm_cmd_name_str(cmd), (*(ipahal_ctx)).hw_type) };
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d no construct function for IMM_CMD=%s, IPA ver %d\n\0".as_ptr()) as *const u8), ((b"ipa_imm_cmd_construct_dummy\0".as_ptr()) as *const u8), (933 as i32), ipahal_imm_cmd_name_str(cmd), (*(ipahal_ctx)).hw_type);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d no construct function for IMM_CMD=%s, IPA ver %d\n\0".as_ptr()) as *const u8), ((b"ipa_imm_cmd_construct_dummy\0".as_ptr()) as *const u8), (933 as i32), ipahal_imm_cmd_name_str(cmd), (*(ipahal_ctx)).hw_type);
            }
        }
    }
    { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipahal_124();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_imm_cmd_pyld);
}

// source line 938
unsafe extern "C" fn ipa_imm_cmd_modify_dummy(mut cmd: u32, mut cmd_data: *const core::ffi::c_void, mut params: *const core::ffi::c_void, mut params_mask: *const core::ffi::c_void) -> i32 {
    {
        { {
}
_printk(((b"\x013ipahal %s:%d no modify function for IMM_CMD=%s, IPA ver %d\n\0".as_ptr()) as *const u8), ((b"ipa_imm_cmd_modify_dummy\0".as_ptr()) as *const u8), (945 as i32), ipahal_imm_cmd_name_str(cmd), (*(ipahal_ctx)).hw_type) };
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d no modify function for IMM_CMD=%s, IPA ver %d\n\0".as_ptr()) as *const u8), ((b"ipa_imm_cmd_modify_dummy\0".as_ptr()) as *const u8), (945 as i32), ipahal_imm_cmd_name_str(cmd), (*(ipahal_ctx)).hw_type);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d no modify function for IMM_CMD=%s, IPA ver %d\n\0".as_ptr()) as *const u8), ((b"ipa_imm_cmd_modify_dummy\0".as_ptr()) as *const u8), (945 as i32), ipahal_imm_cmd_name_str(cmd), (*(ipahal_ctx)).hw_type);
            }
        }
    }
    { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipahal_125();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    return ((22 as i32)).wrapping_neg();
}

// source line 1083
unsafe extern "C" fn ipahal_imm_cmd_init(mut ipa_hw_type: u32) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut zero_obj: ipahal_imm_cmd_obj = core::mem::zeroed::<ipahal_imm_cmd_obj>();
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Entry - HW_TYPE=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_imm_cmd_init\0".as_ptr()) as *const u8), (1089 as i32), ipa_hw_type);
            }
        }
    }
    if ((((ipa_hw_type) < ((0 as u32)))) || (((ipa_hw_type) >= ((((26 as i32)) as u32))))) {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d invalid IPA HW type (%d)\n\0".as_ptr()) as *const u8), ((b"ipahal_imm_cmd_init\0".as_ptr()) as *const u8), (1092 as i32), ipa_hw_type) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d invalid IPA HW type (%d)\n\0".as_ptr()) as *const u8), ((b"ipahal_imm_cmd_init\0".as_ptr()) as *const u8), (1092 as i32), ipa_hw_type);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d invalid IPA HW type (%d)\n\0".as_ptr()) as *const u8), ((b"ipahal_imm_cmd_init\0".as_ptr()) as *const u8), (1092 as i32), ipa_hw_type);
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    memset((((((&raw mut (zero_obj))) as *mut ipahal_imm_cmd_obj)) as *mut core::ffi::c_void), (0 as i32), (24u64));
    {
        i = (10 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (ipa_hw_type))) { break '__kf_loop_1; }
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((17 as i32)))) { break '__kf_loop_2; }
                    if (!((memcmp((((((((((((((&raw mut (ipahal_imm_cmd_objs))) as *mut [ipahal_imm_cmd_obj; 17])).wrapping_offset((((i).wrapping_add((1 as i32)))) as isize))) as *mut ipahal_imm_cmd_obj)).wrapping_offset((j) as isize))) as *mut ipahal_imm_cmd_obj)) as *const core::ffi::c_void), (((((&raw mut (zero_obj))) as *mut ipahal_imm_cmd_obj)) as *const core::ffi::c_void), (24u64))) != 0)) {
                        memcpy((((((((((((((&raw mut (ipahal_imm_cmd_objs))) as *mut [ipahal_imm_cmd_obj; 17])).wrapping_offset((((i).wrapping_add((1 as i32)))) as isize))) as *mut ipahal_imm_cmd_obj)).wrapping_offset((j) as isize))) as *mut ipahal_imm_cmd_obj)) as *mut core::ffi::c_void), (((((((((((((&raw mut (ipahal_imm_cmd_objs))) as *mut [ipahal_imm_cmd_obj; 17])).wrapping_offset((i) as isize))) as *mut ipahal_imm_cmd_obj)).wrapping_offset((j) as isize))) as *mut ipahal_imm_cmd_obj)) as *const core::ffi::c_void), (24u64));
                    } else {
                        if (!((((*((((((((&raw mut (ipahal_imm_cmd_objs))) as *mut [ipahal_imm_cmd_obj; 17])).wrapping_offset((((i).wrapping_add((1 as i32)))) as isize))) as *mut ipahal_imm_cmd_obj)).wrapping_offset((j) as isize))).opcode) != 0)) {
                            {
                                { {
}
_printk(((b"\x013ipahal %s:%d imm_cmd=%s with zero opcode ipa_ver=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_imm_cmd_init\0".as_ptr()) as *const u8), (1112 as i32), ipahal_imm_cmd_name_str(((j) as u32)), ((i).wrapping_add((1 as i32)))) };
                                {
                                    if !(ipa3_get_ipc_logbuf()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d imm_cmd=%s with zero opcode ipa_ver=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_imm_cmd_init\0".as_ptr()) as *const u8), (1112 as i32), ipahal_imm_cmd_name_str(((j) as u32)), ((i).wrapping_add((1 as i32))));
                                    }
                                }
                                {
                                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d imm_cmd=%s with zero opcode ipa_ver=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_imm_cmd_init\0".as_ptr()) as *const u8), (1112 as i32), ipahal_imm_cmd_name_str(((j) as u32)), ((i).wrapping_add((1 as i32))));
                                    }
                                }
                            }
                            { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipahal_126();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
                        }
                        if (!((((*((((((((&raw mut (ipahal_imm_cmd_objs))) as *mut [ipahal_imm_cmd_obj; 17])).wrapping_offset((((i).wrapping_add((1 as i32)))) as isize))) as *mut ipahal_imm_cmd_obj)).wrapping_offset((j) as isize))).construct).is_some())) {
                            {
                                { {
}
_printk(((b"\x013ipahal %s:%d imm_cmd=%s with NULL construct func ipa_ver=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_imm_cmd_init\0".as_ptr()) as *const u8), (1118 as i32), ipahal_imm_cmd_name_str(((j) as u32)), ((i).wrapping_add((1 as i32)))) };
                                {
                                    if !(ipa3_get_ipc_logbuf()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d imm_cmd=%s with NULL construct func ipa_ver=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_imm_cmd_init\0".as_ptr()) as *const u8), (1118 as i32), ipahal_imm_cmd_name_str(((j) as u32)), ((i).wrapping_add((1 as i32))));
                                    }
                                }
                                {
                                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d imm_cmd=%s with NULL construct func ipa_ver=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_imm_cmd_init\0".as_ptr()) as *const u8), (1118 as i32), ipahal_imm_cmd_name_str(((j) as u32)), ((i).wrapping_add((1 as i32))));
                                    }
                                }
                            }
                            { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipahal_127();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
                        }
                    }
                }
            }
        }
    }
    return (0 as i32);
}

// source line 1132
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipahal_imm_cmd_name_str(mut cmd_name: u32) -> *const u8 {
    if ((((cmd_name) < ((0 as u32)))) || (((cmd_name) >= ((((17 as i32)) as u32))))) {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d requested name of invalid imm_cmd=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_imm_cmd_name_str\0".as_ptr()) as *const u8), (1135 as i32), cmd_name) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d requested name of invalid imm_cmd=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_imm_cmd_name_str\0".as_ptr()) as *const u8), (1135 as i32), cmd_name);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d requested name of invalid imm_cmd=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_imm_cmd_name_str\0".as_ptr()) as *const u8), (1135 as i32), cmd_name);
                }
            }
        }
        return ((b"Invalid IMM_CMD\0".as_ptr()) as *const u8);
    }
    return (*((((&raw mut (ipahal_imm_cmd_name_to_str))) as *mut *const u8)).wrapping_offset((cmd_name) as isize));
}

// source line 1145
unsafe extern "C" fn ipahal_imm_cmd_get_opcode(mut cmd: u32) -> u16 {
    let mut opcode: u32 = 0 as u32;
    if ((cmd) >= ((((17 as i32)) as u32))) {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d Invalid immediate command imm_cmd=%u\n\0".as_ptr()) as *const u8), ((b"ipahal_imm_cmd_get_opcode\0".as_ptr()) as *const u8), (1150 as i32), cmd) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Invalid immediate command imm_cmd=%u\n\0".as_ptr()) as *const u8), ((b"ipahal_imm_cmd_get_opcode\0".as_ptr()) as *const u8), (1150 as i32), cmd);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Invalid immediate command imm_cmd=%u\n\0".as_ptr()) as *const u8), ((b"ipahal_imm_cmd_get_opcode\0".as_ptr()) as *const u8), (1150 as i32), cmd);
                }
            }
        }
        ipa_assert();
        return ((((14 as i32)).wrapping_neg()) as u16);
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Get opcode of IMM_CMD=%s\n\0".as_ptr()) as *const u8), ((b"ipahal_imm_cmd_get_opcode\0".as_ptr()) as *const u8), (1156 as i32), ipahal_imm_cmd_name_str(cmd));
            }
        }
    }
    opcode = ((((*((((((((&raw mut (ipahal_imm_cmd_objs))) as *mut [ipahal_imm_cmd_obj; 17])).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))) as *mut ipahal_imm_cmd_obj)).wrapping_offset((cmd) as isize))).opcode) as u32);
    if ((opcode) == (((((1 as i32)).wrapping_neg()) as u32))) {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d Try to get opcode of obsolete IMM_CMD=%s\n\0".as_ptr()) as *const u8), ((b"ipahal_imm_cmd_get_opcode\0".as_ptr()) as *const u8), (1160 as i32), ipahal_imm_cmd_name_str(cmd)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Try to get opcode of obsolete IMM_CMD=%s\n\0".as_ptr()) as *const u8), ((b"ipahal_imm_cmd_get_opcode\0".as_ptr()) as *const u8), (1160 as i32), ipahal_imm_cmd_name_str(cmd));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Try to get opcode of obsolete IMM_CMD=%s\n\0".as_ptr()) as *const u8), ((b"ipahal_imm_cmd_get_opcode\0".as_ptr()) as *const u8), (1160 as i32), ipahal_imm_cmd_name_str(cmd));
                }
            }
        }
        ipa_assert();
        return ((((14 as i32)).wrapping_neg()) as u16);
    }
    return ((opcode) as u16);
}

// source line 1174
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipahal_construct_imm_cmd(mut cmd: u32, mut params: *const core::ffi::c_void, mut is_atomic_ctx: bool) -> *mut ipahal_imm_cmd_pyld {
    if (!(!(params).is_null())) {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d Input error: params=%pK\n\0".as_ptr()) as *const u8), ((b"ipahal_construct_imm_cmd\0".as_ptr()) as *const u8), (1178 as i32), params) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Input error: params=%pK\n\0".as_ptr()) as *const u8), ((b"ipahal_construct_imm_cmd\0".as_ptr()) as *const u8), (1178 as i32), params);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Input error: params=%pK\n\0".as_ptr()) as *const u8), ((b"ipahal_construct_imm_cmd\0".as_ptr()) as *const u8), (1178 as i32), params);
                }
            }
        }
        ipa_assert();
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_imm_cmd_pyld);
    }
    if ((cmd) >= ((((17 as i32)) as u32))) {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d Invalid immediate command %u\n\0".as_ptr()) as *const u8), ((b"ipahal_construct_imm_cmd\0".as_ptr()) as *const u8), (1184 as i32), cmd) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Invalid immediate command %u\n\0".as_ptr()) as *const u8), ((b"ipahal_construct_imm_cmd\0".as_ptr()) as *const u8), (1184 as i32), cmd);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Invalid immediate command %u\n\0".as_ptr()) as *const u8), ((b"ipahal_construct_imm_cmd\0".as_ptr()) as *const u8), (1184 as i32), cmd);
                }
            }
        }
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_imm_cmd_pyld);
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d construct IMM_CMD:%s\n\0".as_ptr()) as *const u8), ((b"ipahal_construct_imm_cmd\0".as_ptr()) as *const u8), (1188 as i32), ipahal_imm_cmd_name_str(cmd));
            }
        }
    }
    return ((((*((((((((&raw mut (ipahal_imm_cmd_objs))) as *mut [ipahal_imm_cmd_obj; 17])).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))) as *mut ipahal_imm_cmd_obj)).wrapping_offset((cmd) as isize))).construct).unwrap_unchecked())(cmd, params, is_atomic_ctx);
}

// source line 1202
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipahal_modify_imm_cmd(mut cmd: u32, mut cmd_data: *const core::ffi::c_void, mut params: *const core::ffi::c_void, mut params_mask: *const core::ffi::c_void) -> i32 {
    if (((((!(!(cmd_data).is_null()))) || ((!(!(params).is_null()))))) || ((!(!(params_mask).is_null())))) {
        { let mut __ret_do_once: bool = true;
if ((core::hint::unlikely(__ret_do_once)) && (({ #[unsafe(link_section = ".data..once")]
#[used(compiler)]
static mut __already_done: bool = false;
let mut __ret_once: bool = ((0 as i32)) != 0;
if core::hint::unlikely((!(__already_done))) {
    __already_done = ((1 as i32)) != 0;
    __ret_once = ((1 as i32)) != 0;
}
((core::hint::unlikely(__ret_once)) as i64) }) != 0)) {
    { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    {
    }
    __warn_printk(((b"Input error: cmd_data=%pK params=%pK params_mask=%pK\n\0".as_ptr()) as *const u8), cmd_data, params, params_mask);
    __kabi_asm_ipam_ipahal_128();
    {
    }
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
}
((core::hint::unlikely(__ret_do_once)) as i64) };
        return ((22 as i32)).wrapping_neg();
    }
    if ((cmd) >= ((((17 as i32)) as u32))) {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d Invalid immediate command %u\n\0".as_ptr()) as *const u8), ((b"ipahal_modify_imm_cmd\0".as_ptr()) as *const u8), (1216 as i32), cmd) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Invalid immediate command %u\n\0".as_ptr()) as *const u8), ((b"ipahal_modify_imm_cmd\0".as_ptr()) as *const u8), (1216 as i32), cmd);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Invalid immediate command %u\n\0".as_ptr()) as *const u8), ((b"ipahal_modify_imm_cmd\0".as_ptr()) as *const u8), (1216 as i32), cmd);
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Modify IMM_CMD:%s\n\0".as_ptr()) as *const u8), ((b"ipahal_modify_imm_cmd\0".as_ptr()) as *const u8), (1220 as i32), ipahal_imm_cmd_name_str(cmd));
            }
        }
    }
    return ((((*((((((((&raw mut (ipahal_imm_cmd_objs))) as *mut [ipahal_imm_cmd_obj; 17])).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))) as *mut ipahal_imm_cmd_obj)).wrapping_offset((cmd) as isize))).modify).unwrap_unchecked())(cmd, cmd_data, params, params_mask);
}

// source line 1239
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipahal_construct_nop_imm_cmd(mut skip_pipline_clear: bool, mut pipline_clr_opt: u32, mut is_atomic_ctx: bool) -> *mut ipahal_imm_cmd_pyld {
    let mut cmd: ipahal_imm_cmd_register_write = core::mem::zeroed::<ipahal_imm_cmd_register_write>();
    let mut cmd_pyld: *mut ipahal_imm_cmd_pyld = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_imm_cmd_pyld);
    memset((((((&raw mut (cmd))) as *mut ipahal_imm_cmd_register_write)) as *mut core::ffi::c_void), (0 as i32), (20u64));
    (cmd).skip_pipeline_clear = skip_pipline_clear;
    (cmd).pipeline_clear_options = pipline_clr_opt;
    (cmd).value_mask = (0 as u32);
    cmd_pyld = ipahal_construct_imm_cmd((((7 as i32)) as u32), (((((&raw mut (cmd))) as *mut ipahal_imm_cmd_register_write)) as *const core::ffi::c_void), is_atomic_ctx);
    if (!(!(cmd_pyld).is_null())) {
        { {
}
_printk(((b"\x013ipahal %s:%d failed to construct register_write imm cmd\n\0".as_ptr()) as *const u8), ((b"ipahal_construct_nop_imm_cmd\0".as_ptr()) as *const u8), (1256 as i32)) };
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d failed to construct register_write imm cmd\n\0".as_ptr()) as *const u8), ((b"ipahal_construct_nop_imm_cmd\0".as_ptr()) as *const u8), (1256 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d failed to construct register_write imm cmd\n\0".as_ptr()) as *const u8), ((b"ipahal_construct_nop_imm_cmd\0".as_ptr()) as *const u8), (1256 as i32));
            }
        }
    }
    return cmd_pyld;
}

// source line 1268
unsafe extern "C" fn pkt_status_parse_exception(mut is_ipv6: bool, mut exception: u64) -> u32 {
    let mut exception_type: u32 = (0 as u32);
    match ((exception) as i128) {
        0 => '__kf_sw_1: {
            exception_type = (0 as u32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            exception_type = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            exception_type = (((2 as i32)) as u32);
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            exception_type = (((3 as i32)) as u32);
            break '__kf_sw_1;
        },
        10 => '__kf_sw_1: {
            exception_type = (((5 as i32)) as u32);
            break '__kf_sw_1;
        },
        16 => '__kf_sw_1: {
            exception_type = (((6 as i32)) as u32);
            break '__kf_sw_1;
        },
        32 => '__kf_sw_1: {
            exception_type = (((7 as i32)) as u32);
            break '__kf_sw_1;
        },
        64 => '__kf_sw_1: {
            if is_ipv6 {
                exception_type = (((9 as i32)) as u32);
            } else {
                exception_type = (((8 as i32)) as u32);
            }
            break '__kf_sw_1;
        },
        128 => '__kf_sw_1: {
            exception_type = (((10 as i32)) as u32);
            break '__kf_sw_1;
        },
        129 => '__kf_sw_1: {
            exception_type = (((11 as i32)) as u32);
            break '__kf_sw_1;
        },
        131 => '__kf_sw_1: {
            exception_type = (((12 as i32)) as u32);
            break '__kf_sw_1;
        },
        136 => '__kf_sw_1: {
            exception_type = (((13 as i32)) as u32);
            break '__kf_sw_1;
        },
        229 => '__kf_sw_1: {
            exception_type = (((14 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x013ipahal %s:%d unsupported Status Exception type 0x%llx\n\0".as_ptr()) as *const u8), ((b"pkt_status_parse_exception\0".as_ptr()) as *const u8), (1318 as i32), exception) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d unsupported Status Exception type 0x%llx\n\0".as_ptr()) as *const u8), ((b"pkt_status_parse_exception\0".as_ptr()) as *const u8), (1318 as i32), exception);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d unsupported Status Exception type 0x%llx\n\0".as_ptr()) as *const u8), ((b"pkt_status_parse_exception\0".as_ptr()) as *const u8), (1318 as i32), exception);
                    }
                }
            }
            { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipahal_129();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
        },
    }
    return exception_type;
}

// source line 1325
unsafe extern "C" fn __ipa_parse_gen_pkt(mut status: *mut ipahal_pkt_status, mut unparsed_status: *const core::ffi::c_void) {
    let mut is_ipv6: bool = false;
    let mut hw_status: *mut ipa_pkt_status_hw = ((unparsed_status) as *mut ipa_pkt_status_hw);
    is_ipv6 = ((if (((((ipa_gen_pkt_status_hw::__bf_get_status_mask((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw))) as i32)) & ((128 as i32)))) != 0 { (0 as i32) } else { (1 as i32) })) != 0;
    (*(status)).pkt_len = ((ipa_gen_pkt_status_hw::__bf_get_pkt_len((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw))) as u32);
    (*(status)).endp_src_idx = ((ipa_gen_pkt_status_hw::__bf_get_endp_src_idx((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw))) as u8);
    (*(status)).endp_dest_idx = ((ipa_gen_pkt_status_hw::__bf_get_endp_dest_idx((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw))) as u8);
    (*(status)).metadata = ((ipa_gen_pkt_status_hw::__bf_get_metadata((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw))) as u32);
    (*(status)).flt_local = (ipa_gen_pkt_status_hw::__bf_get_flt_local((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw))) != 0;
    (*(status)).flt_hash = (ipa_gen_pkt_status_hw::__bf_get_flt_hash((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw))) != 0;
    (*(status)).flt_global = (ipa_gen_pkt_status_hw::__bf_get_flt_hash((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw))) != 0;
    (*(status)).flt_ret_hdr = (ipa_gen_pkt_status_hw::__bf_get_flt_ret_hdr((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw))) != 0;
    (*(status)).flt_miss = ((((ipa_gen_pkt_status_hw::__bf_get_rt_rule_id((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw))) as i32)) == ((1023 as i32)));
    (*(status)).flt_rule_id = ((ipa_gen_pkt_status_hw::__bf_get_flt_rule_id((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw))) as u16);
    (*(status)).rt_local = (ipa_gen_pkt_status_hw::__bf_get_rt_local((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw))) != 0;
    (*(status)).rt_hash = (ipa_gen_pkt_status_hw::__bf_get_rt_hash((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw))) != 0;
    (*(status)).ucp = (ipa_gen_pkt_status_hw::__bf_get_ucp((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw))) != 0;
    (*(status)).rt_tbl_idx = ((ipa_gen_pkt_status_hw::__bf_get_rt_tbl_idx((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw))) as u8);
    (*(status)).rt_miss = ((((ipa_gen_pkt_status_hw::__bf_get_rt_rule_id((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw))) as i32)) == ((1023 as i32)));
    (*(status)).rt_rule_id = ((ipa_gen_pkt_status_hw::__bf_get_rt_rule_id((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw))) as u16);
    (*(status)).nat_hit = (ipa_gen_pkt_status_hw::__bf_get_nat_hit((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw))) != 0;
    (*(status)).nat_entry_idx = ((ipa_gen_pkt_status_hw::__bf_get_nat_entry_idx((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw))) as u16);
    (*(status)).tag_info = ipa_gen_pkt_status_hw::__bf_get_tag_info((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw));
    (*(status)).seq_num = ((ipa_gen_pkt_status_hw::__bf_get_seq_num((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw))) as u8);
    (*(status)).time_of_day_ctr = ((ipa_gen_pkt_status_hw::__bf_get_time_of_day_ctr((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw))) as u32);
    (*(status)).hdr_local = (ipa_gen_pkt_status_hw::__bf_get_hdr_local((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw))) != 0;
    (*(status)).hdr_offset = ((ipa_gen_pkt_status_hw::__bf_get_hdr_offset((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw))) as u16);
    (*(status)).frag_hit = (ipa_gen_pkt_status_hw::__bf_get_frag_hit((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw))) != 0;
    (*(status)).frag_rule = ((ipa_gen_pkt_status_hw::__bf_get_frag_rule((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw))) as u8);
    (*(status)).nat_type = ((ipa_gen_pkt_status_hw::__bf_get_nat_type((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw))) as u32);
    (*(status)).exception = pkt_status_parse_exception(is_ipv6, ipa_gen_pkt_status_hw::__bf_get_exception((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw)));
}

// source line 1366
unsafe extern "C" fn __ipa_parse_frag_pkt(mut status: *mut ipahal_pkt_status, mut unparsed_status: *const core::ffi::c_void) {
    let mut hw_status: *mut ipa_pkt_status_hw = ((unparsed_status) as *mut ipa_pkt_status_hw);
    (*(status)).frag_rule_idx = ((ipa_frag_pkt_status_hw::__bf_get_frag_rule_idx((((&raw mut (*(hw_status)).frag_pkt)) as *const ipa_frag_pkt_status_hw))) as u8);
    (*(status)).tbl_idx = (ipa_frag_pkt_status_hw::__bf_get_tbl_idx((((&raw mut (*(hw_status)).frag_pkt)) as *const ipa_frag_pkt_status_hw))) != 0;
    (*(status)).src_ip_addr = ((ipa_frag_pkt_status_hw::__bf_get_src_ip_addr((((&raw mut (*(hw_status)).frag_pkt)) as *const ipa_frag_pkt_status_hw))) as u32);
    (*(status)).dest_ip_addr = ((ipa_frag_pkt_status_hw::__bf_get_dest_ip_addr((((&raw mut (*(hw_status)).frag_pkt)) as *const ipa_frag_pkt_status_hw))) as u32);
    (*(status)).protocol = ((ipa_frag_pkt_status_hw::__bf_get_protocol((((&raw mut (*(hw_status)).frag_pkt)) as *const ipa_frag_pkt_status_hw))) as u8);
    (*(status)).ip_id = ((ipa_frag_pkt_status_hw::__bf_get_ip_id((((&raw mut (*(hw_status)).frag_pkt)) as *const ipa_frag_pkt_status_hw))) as u16);
    (*(status)).tlated_ip_addr = ((ipa_frag_pkt_status_hw::__bf_get_tlated_ip_addr((((&raw mut (*(hw_status)).frag_pkt)) as *const ipa_frag_pkt_status_hw))) as u32);
    (*(status)).ip_cksum_diff = ((ipa_frag_pkt_status_hw::__bf_get_ip_cksum_diff((((&raw mut (*(hw_status)).frag_pkt)) as *const ipa_frag_pkt_status_hw))) as u16);
    (*(status)).endp_src_idx = ((ipa_frag_pkt_status_hw::__bf_get_endp_src_idx((((&raw mut (*(hw_status)).frag_pkt)) as *const ipa_frag_pkt_status_hw))) as u8);
    (*(status)).endp_dest_idx = ((ipa_frag_pkt_status_hw::__bf_get_endp_dest_idx((((&raw mut (*(hw_status)).frag_pkt)) as *const ipa_frag_pkt_status_hw))) as u8);
    (*(status)).metadata = ((ipa_frag_pkt_status_hw::__bf_get_metadata((((&raw mut (*(hw_status)).frag_pkt)) as *const ipa_frag_pkt_status_hw))) as u32);
    (*(status)).seq_num = ((ipa_frag_pkt_status_hw::__bf_get_seq_num((((&raw mut (*(hw_status)).frag_pkt)) as *const ipa_frag_pkt_status_hw))) as u8);
    (*(status)).hdr_local = (ipa_frag_pkt_status_hw::__bf_get_hdr_local((((&raw mut (*(hw_status)).frag_pkt)) as *const ipa_frag_pkt_status_hw))) != 0;
    (*(status)).hdr_offset = ((ipa_frag_pkt_status_hw::__bf_get_hdr_offset((((&raw mut (*(hw_status)).frag_pkt)) as *const ipa_frag_pkt_status_hw))) as u16);
    (*(status)).exception = ((ipa_frag_pkt_status_hw::__bf_get_exception((((&raw mut (*(hw_status)).frag_pkt)) as *const ipa_frag_pkt_status_hw))) as u32);
    (*(status)).nat_type = ((ipa_frag_pkt_status_hw::__bf_get_nat_type((((&raw mut (*(hw_status)).frag_pkt)) as *const ipa_frag_pkt_status_hw))) as u32);
}

// source line 1390
unsafe extern "C" fn __ipa_parse_gen_pkt_v5_0(mut status: *mut ipahal_pkt_status, mut unparsed_status: *const core::ffi::c_void) {
    let mut is_ipv6: bool = false;
    let mut hw_status: *mut ipa_pkt_status_hw_v5_0 = ((unparsed_status) as *mut ipa_pkt_status_hw_v5_0);
    is_ipv6 = ((if (((((ipa_gen_pkt_status_hw_v5_0::__bf_get_status_mask((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw_v5_0))) as i32)) & ((128 as i32)))) != 0 { (0 as i32) } else { (1 as i32) })) != 0;
    (*(status)).pkt_len = ((ipa_gen_pkt_status_hw_v5_0::__bf_get_pkt_len((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw_v5_0))) as u32);
    (*(status)).endp_src_idx = ((ipa_gen_pkt_status_hw_v5_0::__bf_get_endp_src_idx((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw_v5_0))) as u8);
    (*(status)).endp_dest_idx = ((ipa_gen_pkt_status_hw_v5_0::__bf_get_endp_dest_idx((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw_v5_0))) as u8);
    (*(status)).metadata = ((ipa_gen_pkt_status_hw_v5_0::__bf_get_metadata((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw_v5_0))) as u32);
    (*(status)).flt_local = (ipa_gen_pkt_status_hw_v5_0::__bf_get_flt_local((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw_v5_0))) != 0;
    (*(status)).flt_hash = (ipa_gen_pkt_status_hw_v5_0::__bf_get_flt_hash((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw_v5_0))) != 0;
    (*(status)).flt_global = (ipa_gen_pkt_status_hw_v5_0::__bf_get_flt_hash((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw_v5_0))) != 0;
    (*(status)).flt_ret_hdr = (ipa_gen_pkt_status_hw_v5_0::__bf_get_flt_ret_hdr((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw_v5_0))) != 0;
    (*(status)).flt_miss = ((((ipa_gen_pkt_status_hw_v5_0::__bf_get_rt_rule_id((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw_v5_0))) as i32)) == ((1023 as i32)));
    (*(status)).flt_rule_id = ((ipa_gen_pkt_status_hw_v5_0::__bf_get_flt_rule_id((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw_v5_0))) as u16);
    (*(status)).rt_local = (ipa_gen_pkt_status_hw_v5_0::__bf_get_rt_local((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw_v5_0))) != 0;
    (*(status)).rt_hash = (ipa_gen_pkt_status_hw_v5_0::__bf_get_rt_hash((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw_v5_0))) != 0;
    (*(status)).ucp = (ipa_gen_pkt_status_hw_v5_0::__bf_get_ucp((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw_v5_0))) != 0;
    (*(status)).rt_tbl_idx = ((ipa_gen_pkt_status_hw_v5_0::__bf_get_rt_tbl_idx((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw_v5_0))) as u8);
    (*(status)).rt_miss = ((((ipa_gen_pkt_status_hw_v5_0::__bf_get_rt_rule_id((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw_v5_0))) as i32)) == ((1023 as i32)));
    (*(status)).rt_rule_id = ((ipa_gen_pkt_status_hw_v5_0::__bf_get_rt_rule_id((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw_v5_0))) as u16);
    (*(status)).nat_hit = (ipa_gen_pkt_status_hw_v5_0::__bf_get_nat_hit((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw_v5_0))) != 0;
    (*(status)).nat_entry_idx = ((ipa_gen_pkt_status_hw_v5_0::__bf_get_nat_entry_idx((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw_v5_0))) as u16);
    (*(status)).tag_info = ipa_gen_pkt_status_hw_v5_0::__bf_get_tag_info((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw_v5_0));
    (*(status)).seq_num = ((ipa_gen_pkt_status_hw_v5_0::__bf_get_seq_num((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw_v5_0))) as u8);
    (*(status)).time_of_day_ctr = ((ipa_gen_pkt_status_hw_v5_0::__bf_get_time_of_day_ctr((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw_v5_0))) as u32);
    (*(status)).hdr_local = (ipa_gen_pkt_status_hw_v5_0::__bf_get_hdr_local((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw_v5_0))) != 0;
    (*(status)).hdr_offset = ((ipa_gen_pkt_status_hw_v5_0::__bf_get_hdr_offset((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw_v5_0))) as u16);
    (*(status)).frag_hit = (ipa_gen_pkt_status_hw_v5_0::__bf_get_frag_hit((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw_v5_0))) != 0;
    (*(status)).frag_rule = ((ipa_gen_pkt_status_hw_v5_0::__bf_get_frag_rule((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw_v5_0))) as u8);
    (*(status)).nat_type = ((ipa_gen_pkt_status_hw_v5_0::__bf_get_nat_type((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw_v5_0))) as u32);
    (*(status)).exception = pkt_status_parse_exception(is_ipv6, ipa_gen_pkt_status_hw_v5_0::__bf_get_exception((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw_v5_0)));
}

// source line 1431
unsafe extern "C" fn __ipa_parse_frag_pkt_v5_0(mut status: *mut ipahal_pkt_status, mut unparsed_status: *const core::ffi::c_void) {
    let mut hw_status: *mut ipa_pkt_status_hw_v5_0 = ((unparsed_status) as *mut ipa_pkt_status_hw_v5_0);
    (*(status)).frag_rule_idx = ((ipa_frag_pkt_status_hw_v5_0::__bf_get_frag_rule_idx((((&raw mut (*(hw_status)).frag_pkt)) as *const ipa_frag_pkt_status_hw_v5_0))) as u8);
    (*(status)).tbl_idx = (ipa_frag_pkt_status_hw_v5_0::__bf_get_tbl_idx((((&raw mut (*(hw_status)).frag_pkt)) as *const ipa_frag_pkt_status_hw_v5_0))) != 0;
    (*(status)).src_ip_addr = ((ipa_frag_pkt_status_hw_v5_0::__bf_get_src_ip_addr((((&raw mut (*(hw_status)).frag_pkt)) as *const ipa_frag_pkt_status_hw_v5_0))) as u32);
    (*(status)).dest_ip_addr = ((ipa_frag_pkt_status_hw_v5_0::__bf_get_dest_ip_addr((((&raw mut (*(hw_status)).frag_pkt)) as *const ipa_frag_pkt_status_hw_v5_0))) as u32);
    (*(status)).protocol = ((ipa_frag_pkt_status_hw_v5_0::__bf_get_protocol((((&raw mut (*(hw_status)).frag_pkt)) as *const ipa_frag_pkt_status_hw_v5_0))) as u8);
    (*(status)).ip_id = ((ipa_frag_pkt_status_hw_v5_0::__bf_get_ip_id((((&raw mut (*(hw_status)).frag_pkt)) as *const ipa_frag_pkt_status_hw_v5_0))) as u16);
    (*(status)).tlated_ip_addr = ((ipa_frag_pkt_status_hw_v5_0::__bf_get_tlated_ip_addr((((&raw mut (*(hw_status)).frag_pkt)) as *const ipa_frag_pkt_status_hw_v5_0))) as u32);
    (*(status)).ip_cksum_diff = ((ipa_frag_pkt_status_hw_v5_0::__bf_get_ip_cksum_diff((((&raw mut (*(hw_status)).frag_pkt)) as *const ipa_frag_pkt_status_hw_v5_0))) as u16);
    (*(status)).endp_src_idx = ((ipa_frag_pkt_status_hw_v5_0::__bf_get_endp_src_idx((((&raw mut (*(hw_status)).frag_pkt)) as *const ipa_frag_pkt_status_hw_v5_0))) as u8);
    (*(status)).endp_dest_idx = ((ipa_frag_pkt_status_hw_v5_0::__bf_get_endp_dest_idx((((&raw mut (*(hw_status)).frag_pkt)) as *const ipa_frag_pkt_status_hw_v5_0))) as u8);
    (*(status)).metadata = ((ipa_frag_pkt_status_hw_v5_0::__bf_get_metadata((((&raw mut (*(hw_status)).frag_pkt)) as *const ipa_frag_pkt_status_hw_v5_0))) as u32);
    (*(status)).seq_num = ((ipa_frag_pkt_status_hw_v5_0::__bf_get_seq_num((((&raw mut (*(hw_status)).frag_pkt)) as *const ipa_frag_pkt_status_hw_v5_0))) as u8);
    (*(status)).hdr_local = (ipa_frag_pkt_status_hw_v5_0::__bf_get_hdr_local((((&raw mut (*(hw_status)).frag_pkt)) as *const ipa_frag_pkt_status_hw_v5_0))) != 0;
    (*(status)).hdr_offset = ((ipa_frag_pkt_status_hw_v5_0::__bf_get_hdr_offset((((&raw mut (*(hw_status)).frag_pkt)) as *const ipa_frag_pkt_status_hw_v5_0))) as u16);
    (*(status)).exception = ((ipa_frag_pkt_status_hw_v5_0::__bf_get_exception((((&raw mut (*(hw_status)).frag_pkt)) as *const ipa_frag_pkt_status_hw_v5_0))) as u32);
    (*(status)).nat_type = ((ipa_frag_pkt_status_hw_v5_0::__bf_get_nat_type((((&raw mut (*(hw_status)).frag_pkt)) as *const ipa_frag_pkt_status_hw_v5_0))) as u32);
}

// source line 1455
unsafe extern "C" fn __ipa_parse_gen_pkt_v5_5(mut status: *mut ipahal_pkt_status, mut unparsed_status: *const core::ffi::c_void) {
    let mut is_ipv6: bool = false;
    let mut hw_status: *mut ipa_pkt_status_hw_v5_5 = ((unparsed_status) as *mut ipa_pkt_status_hw_v5_5);
    is_ipv6 = ((if (((((ipa_gen_pkt_status_hw_v5_5::__bf_get_status_mask((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw_v5_5))) as i32)) & ((128 as i32)))) != 0 { (0 as i32) } else { (1 as i32) })) != 0;
    (*(status)).pkt_len = ((ipa_gen_pkt_status_hw_v5_5::__bf_get_pkt_len((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw_v5_5))) as u32);
    (*(status)).endp_src_idx = ((ipa_gen_pkt_status_hw_v5_5::__bf_get_endp_src_idx((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw_v5_5))) as u8);
    (*(status)).endp_dest_idx = ((ipa_gen_pkt_status_hw_v5_5::__bf_get_endp_dest_idx((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw_v5_5))) as u8);
    (*(status)).metadata = ((ipa_gen_pkt_status_hw_v5_5::__bf_get_metadata((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw_v5_5))) as u32);
    (*(status)).flt_local = (ipa_gen_pkt_status_hw_v5_5::__bf_get_flt_local((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw_v5_5))) != 0;
    (*(status)).flt_hash = (ipa_gen_pkt_status_hw_v5_5::__bf_get_flt_hash((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw_v5_5))) != 0;
    (*(status)).flt_global = (ipa_gen_pkt_status_hw_v5_5::__bf_get_flt_hash((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw_v5_5))) != 0;
    (*(status)).flt_ret_hdr = (ipa_gen_pkt_status_hw_v5_5::__bf_get_flt_ret_hdr((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw_v5_5))) != 0;
    (*(status)).flt_miss = ((((ipa_gen_pkt_status_hw_v5_5::__bf_get_rt_rule_id((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw_v5_5))) as i32)) == ((1023 as i32)));
    (*(status)).flt_rule_id = ((ipa_gen_pkt_status_hw_v5_5::__bf_get_flt_rule_id((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw_v5_5))) as u16);
    (*(status)).rt_local = (ipa_gen_pkt_status_hw_v5_5::__bf_get_rt_local((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw_v5_5))) != 0;
    (*(status)).rt_hash = (ipa_gen_pkt_status_hw_v5_5::__bf_get_rt_hash((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw_v5_5))) != 0;
    (*(status)).ucp = (ipa_gen_pkt_status_hw_v5_5::__bf_get_ucp((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw_v5_5))) != 0;
    (*(status)).rt_tbl_idx = ((ipa_gen_pkt_status_hw_v5_5::__bf_get_rt_tbl_idx((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw_v5_5))) as u8);
    (*(status)).rt_miss = ((((ipa_gen_pkt_status_hw_v5_5::__bf_get_rt_rule_id((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw_v5_5))) as i32)) == ((1023 as i32)));
    (*(status)).rt_rule_id = ((ipa_gen_pkt_status_hw_v5_5::__bf_get_rt_rule_id((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw_v5_5))) as u16);
    (*(status)).nat_hit = (ipa_gen_pkt_status_hw_v5_5::__bf_get_nat_hit((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw_v5_5))) != 0;
    (*(status)).nat_entry_idx = ((ipa_gen_pkt_status_hw_v5_5::__bf_get_nat_entry_idx((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw_v5_5))) as u16);
    (*(status)).tag_info = ipa_gen_pkt_status_hw_v5_5::__bf_get_tag_info((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw_v5_5));
    (*(status)).egress_tc = ((ipa_gen_pkt_status_hw_v5_5::__bf_get_egress_tc((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw_v5_5))) as u8);
    (*(status)).ingress_tc = ((ipa_gen_pkt_status_hw_v5_5::__bf_get_ingress_tc((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw_v5_5))) as u8);
    (*(status)).seq_num = ((ipa_gen_pkt_status_hw_v5_5::__bf_get_seq_num((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw_v5_5))) as u8);
    (*(status)).time_of_day_ctr = ((ipa_gen_pkt_status_hw_v5_5::__bf_get_time_of_day_ctr((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw_v5_5))) as u32);
    (*(status)).hdr_local = (ipa_gen_pkt_status_hw_v5_5::__bf_get_hdr_local((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw_v5_5))) != 0;
    (*(status)).hdr_offset = ((ipa_gen_pkt_status_hw_v5_5::__bf_get_hdr_offset((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw_v5_5))) as u16);
    (*(status)).frag_hit = (ipa_gen_pkt_status_hw_v5_5::__bf_get_frag_hit((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw_v5_5))) != 0;
    (*(status)).frag_rule = ((ipa_gen_pkt_status_hw_v5_5::__bf_get_frag_rule((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw_v5_5))) as u8);
    (*(status)).nat_type = ((ipa_gen_pkt_status_hw_v5_5::__bf_get_nat_type((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw_v5_5))) as u32);
    (*(status)).nat_exc_suppress = (ipa_gen_pkt_status_hw_v5_5::__bf_get_nat_exc_suppress((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw_v5_5))) != 0;
    (*(status)).tsp = (ipa_gen_pkt_status_hw_v5_5::__bf_get_tsp((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw_v5_5))) != 0;
    (*(status)).ttl_dec = (ipa_gen_pkt_status_hw_v5_5::__bf_get_ttl_dec((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw_v5_5))) != 0;
    (*(status)).exception = pkt_status_parse_exception(is_ipv6, ipa_gen_pkt_status_hw_v5_5::__bf_get_exception((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw_v5_5)));
}

// source line 1502
unsafe extern "C" fn __ipa_parse_frag_pkt_v5_5(mut status: *mut ipahal_pkt_status, mut unparsed_status: *const core::ffi::c_void) {
    let mut hw_status: *mut ipa_pkt_status_hw_v5_5 = ((unparsed_status) as *mut ipa_pkt_status_hw_v5_5);
    (*(status)).frag_rule_idx = ((ipa_frag_pkt_status_hw_v5_5::__bf_get_frag_rule_idx((((&raw mut (*(hw_status)).frag_pkt)) as *const ipa_frag_pkt_status_hw_v5_5))) as u8);
    (*(status)).tbl_idx = (ipa_frag_pkt_status_hw_v5_5::__bf_get_tbl_idx((((&raw mut (*(hw_status)).frag_pkt)) as *const ipa_frag_pkt_status_hw_v5_5))) != 0;
    (*(status)).src_ip_addr = ((ipa_frag_pkt_status_hw_v5_5::__bf_get_src_ip_addr((((&raw mut (*(hw_status)).frag_pkt)) as *const ipa_frag_pkt_status_hw_v5_5))) as u32);
    (*(status)).dest_ip_addr = ((ipa_frag_pkt_status_hw_v5_5::__bf_get_dest_ip_addr((((&raw mut (*(hw_status)).frag_pkt)) as *const ipa_frag_pkt_status_hw_v5_5))) as u32);
    (*(status)).protocol = ((ipa_frag_pkt_status_hw_v5_5::__bf_get_protocol((((&raw mut (*(hw_status)).frag_pkt)) as *const ipa_frag_pkt_status_hw_v5_5))) as u8);
    (*(status)).ip_id = ((ipa_frag_pkt_status_hw_v5_5::__bf_get_ip_id((((&raw mut (*(hw_status)).frag_pkt)) as *const ipa_frag_pkt_status_hw_v5_5))) as u16);
    (*(status)).tlated_ip_addr = ((ipa_frag_pkt_status_hw_v5_5::__bf_get_tlated_ip_addr((((&raw mut (*(hw_status)).frag_pkt)) as *const ipa_frag_pkt_status_hw_v5_5))) as u32);
    (*(status)).ip_cksum_diff = ((ipa_frag_pkt_status_hw_v5_5::__bf_get_ip_cksum_diff((((&raw mut (*(hw_status)).frag_pkt)) as *const ipa_frag_pkt_status_hw_v5_5))) as u16);
    (*(status)).endp_src_idx = ((ipa_frag_pkt_status_hw_v5_5::__bf_get_endp_src_idx((((&raw mut (*(hw_status)).frag_pkt)) as *const ipa_frag_pkt_status_hw_v5_5))) as u8);
    (*(status)).endp_dest_idx = ((ipa_frag_pkt_status_hw_v5_5::__bf_get_endp_dest_idx((((&raw mut (*(hw_status)).frag_pkt)) as *const ipa_frag_pkt_status_hw_v5_5))) as u8);
    (*(status)).metadata = ((ipa_frag_pkt_status_hw_v5_5::__bf_get_metadata((((&raw mut (*(hw_status)).frag_pkt)) as *const ipa_frag_pkt_status_hw_v5_5))) as u32);
    (*(status)).seq_num = ((ipa_frag_pkt_status_hw_v5_5::__bf_get_seq_num((((&raw mut (*(hw_status)).frag_pkt)) as *const ipa_frag_pkt_status_hw_v5_5))) as u8);
    (*(status)).hdr_local = (ipa_frag_pkt_status_hw_v5_5::__bf_get_hdr_local((((&raw mut (*(hw_status)).frag_pkt)) as *const ipa_frag_pkt_status_hw_v5_5))) != 0;
    (*(status)).hdr_offset = ((ipa_frag_pkt_status_hw_v5_5::__bf_get_hdr_offset((((&raw mut (*(hw_status)).frag_pkt)) as *const ipa_frag_pkt_status_hw_v5_5))) as u16);
    (*(status)).exception = ((ipa_frag_pkt_status_hw_v5_5::__bf_get_exception((((&raw mut (*(hw_status)).frag_pkt)) as *const ipa_frag_pkt_status_hw_v5_5))) as u32);
    (*(status)).nat_type = ((ipa_frag_pkt_status_hw_v5_5::__bf_get_nat_type((((&raw mut (*(hw_status)).frag_pkt)) as *const ipa_frag_pkt_status_hw_v5_5))) as u32);
    (*(status)).hdr_ret = (ipa_frag_pkt_status_hw_v5_5::__bf_get_ret((((&raw mut (*(hw_status)).frag_pkt)) as *const ipa_frag_pkt_status_hw_v5_5))) != 0;
    (*(status)).ll = (ipa_frag_pkt_status_hw_v5_5::__bf_get_ll((((&raw mut (*(hw_status)).frag_pkt)) as *const ipa_frag_pkt_status_hw_v5_5))) != 0;
    (*(status)).ingress_tc = ((ipa_frag_pkt_status_hw_v5_5::__bf_get_ingress_tc((((&raw mut (*(hw_status)).frag_pkt)) as *const ipa_frag_pkt_status_hw_v5_5))) as u8);
    (*(status)).egress_tc = ((ipa_frag_pkt_status_hw_v5_5::__bf_get_egress_tc((((&raw mut (*(hw_status)).frag_pkt)) as *const ipa_frag_pkt_status_hw_v5_5))) as u8);
    (*(status)).pd = (ipa_frag_pkt_status_hw_v5_5::__bf_get_pd((((&raw mut (*(hw_status)).frag_pkt)) as *const ipa_frag_pkt_status_hw_v5_5))) != 0;
}

// source line 1601
#[inline(always)]
unsafe extern "C" fn ipa_hw_opcode_to_opcode(mut hw_opcode: u8) -> u32 {
    let mut opcode: u32 = (0 as u32);
    match ((((hw_opcode) as i32)) as i128) {
        1 => '__kf_sw_1: {
            opcode = (0 as u32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            opcode = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            opcode = (((2 as i32)) as u32);
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            opcode = (((3 as i32)) as u32);
            break '__kf_sw_1;
        },
        16 => '__kf_sw_1: {
            opcode = (((4 as i32)) as u32);
            break '__kf_sw_1;
        },
        32 => '__kf_sw_1: {
            opcode = (((5 as i32)) as u32);
            break '__kf_sw_1;
        },
        64 => '__kf_sw_1: {
            opcode = (((6 as i32)) as u32);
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
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa_hw_opcode_to_opcode\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipahal %s:%d unsupported Status Opcode 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa_hw_opcode_to_opcode\0".as_ptr()) as *const u8), (1629 as i32), ((hw_opcode) as i32)) };
}
 };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d unsupported Status Opcode 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa_hw_opcode_to_opcode\0".as_ptr()) as *const u8), (1629 as i32), ((hw_opcode) as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d unsupported Status Opcode 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa_hw_opcode_to_opcode\0".as_ptr()) as *const u8), (1629 as i32), ((hw_opcode) as i32));
                    }
                }
            }
        },
    }
    return opcode;
}

// source line 1635
#[inline(always)]
unsafe extern "C" fn ipa_hw_nat_type_to_nat_type(mut hw_nat_type: u32) -> u32 {
    let mut nat_type: u32 = (0 as u32);
    match ((hw_nat_type) as i128) {
        0 => '__kf_sw_1: {
            nat_type = (0 as u32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            nat_type = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            nat_type = (((2 as i32)) as u32);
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
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa_hw_nat_type_to_nat_type\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipahal %s:%d unsupported Status NAT type 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa_hw_nat_type_to_nat_type\0".as_ptr()) as *const u8), (1651 as i32), hw_nat_type) };
}
 };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d unsupported Status NAT type 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa_hw_nat_type_to_nat_type\0".as_ptr()) as *const u8), (1651 as i32), hw_nat_type);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d unsupported Status NAT type 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa_hw_nat_type_to_nat_type\0".as_ptr()) as *const u8), (1651 as i32), hw_nat_type);
                    }
                }
            }
        },
    }
    return nat_type;
}

// source line 1657
#[inline(always)]
unsafe extern "C" fn ipa_set_pkt_status_mask(mut hw_status_mask: u16, mut status: *mut ipahal_pkt_status) {
    { let __lp = ((&raw mut (*(status)).status_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((if (((((hw_status_mask) as i32)) & ((1 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) as u32))); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(status)).status_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if (((((hw_status_mask) as i32)) & ((2 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((1 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(status)).status_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if (((((hw_status_mask) as i32)) & ((4 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((2 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(status)).status_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if (((((hw_status_mask) as i32)) & ((8 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((3 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(status)).status_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if (((((hw_status_mask) as i32)) & ((16 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((4 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(status)).status_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if (((((hw_status_mask) as i32)) & ((32 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((5 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(status)).status_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if (((((hw_status_mask) as i32)) & ((64 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((6 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(status)).status_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if (((((hw_status_mask) as i32)) & ((128 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((7 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(status)).status_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if (((((hw_status_mask) as i32)) & ((256 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((8 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(status)).status_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if (((((hw_status_mask) as i32)) & ((512 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((9 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(status)).status_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if (((((hw_status_mask) as i32)) & ((1024 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((10 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(status)).status_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if (((((hw_status_mask) as i32)) & ((2048 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((11 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(status)).status_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if (((((hw_status_mask) as i32)) & ((4096 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((12 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(status)).status_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if (((((hw_status_mask) as i32)) & ((8192 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((13 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(status)).status_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if (((((hw_status_mask) as i32)) & ((16384 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((14 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(status)).status_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if (((((hw_status_mask) as i32)) & ((32768 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((15 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(status)).status_mask)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((65535 as i32)) as u32))); *__lp = __nv; __nv };
}

// source line 1682
#[inline(always)]
unsafe extern "C" fn ipa_set_pkt_status_mask_v5_5(mut hw_status_mask: u16, mut status: *mut ipahal_pkt_status) {
    { let __lp = ((&raw mut (*(status)).status_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((if (((((hw_status_mask) as i32)) & ((1 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) as u32))); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(status)).status_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if (((((hw_status_mask) as i32)) & ((2 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((1 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(status)).status_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if (((((hw_status_mask) as i32)) & ((4 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((2 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(status)).status_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if (((((hw_status_mask) as i32)) & ((8 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((3 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(status)).status_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if (((((hw_status_mask) as i32)) & ((16 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((4 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(status)).status_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if (((((hw_status_mask) as i32)) & ((32 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((5 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(status)).status_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if (((((hw_status_mask) as i32)) & ((64 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((6 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(status)).status_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if (((((hw_status_mask) as i32)) & ((128 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((7 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(status)).status_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if (((((hw_status_mask) as i32)) & ((256 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((8 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(status)).status_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if (((((hw_status_mask) as i32)) & ((512 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((9 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(status)).status_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if (((((hw_status_mask) as i32)) & ((1024 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((10 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(status)).status_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if (((((hw_status_mask) as i32)) & ((2048 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((11 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(status)).status_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if (((((hw_status_mask) as i32)) & ((4096 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((12 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(status)).status_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if (((((hw_status_mask) as i32)) & ((8192 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((13 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(status)).status_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if (((((hw_status_mask) as i32)) & ((16384 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((14 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(status)).status_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if (((((hw_status_mask) as i32)) & ((32768 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) << (((15 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(status)).status_mask)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((65535 as i32)) as u32))); *__lp = __nv; __nv };
}

// source line 1708
unsafe extern "C" fn ipa_pkt_status_parse(mut unparsed_status: *const core::ffi::c_void, mut status: *mut ipahal_pkt_status) {
    let mut hw_status: *mut ipa_pkt_status_hw = ((unparsed_status) as *mut ipa_pkt_status_hw);
    (*(status)).status_opcode = ipa_hw_opcode_to_opcode(((ipa_gen_pkt_status_hw::__bf_get_status_opcode((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw))) as u8));
    if (((*(status)).status_opcode) == ((((1 as i32)) as u32))) {
        ((((*((((&raw mut (ipahal_pkt_status_objs))) as *mut ipahal_pkt_status_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).__parse_frag_pkt).unwrap_unchecked())(status, unparsed_status);
    } else {
        ((((*((((&raw mut (ipahal_pkt_status_objs))) as *mut ipahal_pkt_status_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).__parse_gen_pkt).unwrap_unchecked())(status, unparsed_status);
    }
    (*(status)).nat_type = ipa_hw_nat_type_to_nat_type((*(status)).nat_type);
    ipa_set_pkt_status_mask(((ipa_gen_pkt_status_hw::__bf_get_status_mask((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw))) as u16), status);
}

// source line 1729
unsafe extern "C" fn ipa_pkt_status_parse_v5_0(mut unparsed_status: *const core::ffi::c_void, mut status: *mut ipahal_pkt_status) {
    let mut hw_status: *mut ipa_pkt_status_hw_v5_0 = ((unparsed_status) as *mut ipa_pkt_status_hw_v5_0);
    (*(status)).status_opcode = ipa_hw_opcode_to_opcode(((ipa_gen_pkt_status_hw_v5_0::__bf_get_status_opcode((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw_v5_0))) as u8));
    if (((*(status)).status_opcode) == ((((1 as i32)) as u32))) {
        ((((*((((&raw mut (ipahal_pkt_status_objs))) as *mut ipahal_pkt_status_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).__parse_frag_pkt).unwrap_unchecked())(status, unparsed_status);
    } else {
        ((((*((((&raw mut (ipahal_pkt_status_objs))) as *mut ipahal_pkt_status_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).__parse_gen_pkt).unwrap_unchecked())(status, unparsed_status);
    }
    (*(status)).nat_type = ipa_hw_nat_type_to_nat_type((*(status)).nat_type);
    ipa_set_pkt_status_mask(((ipa_gen_pkt_status_hw_v5_0::__bf_get_status_mask((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw_v5_0))) as u16), status);
}

// source line 1750
unsafe extern "C" fn ipa_pkt_status_parse_v5_5(mut unparsed_status: *const core::ffi::c_void, mut status: *mut ipahal_pkt_status) {
    let mut hw_status: *mut ipa_pkt_status_hw_v5_5 = ((unparsed_status) as *mut ipa_pkt_status_hw_v5_5);
    (*(status)).status_opcode = ipa_hw_opcode_to_opcode(((ipa_gen_pkt_status_hw_v5_5::__bf_get_status_opcode((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw_v5_5))) as u8));
    if (((*(status)).status_opcode) == ((((1 as i32)) as u32))) {
        ((((*((((&raw mut (ipahal_pkt_status_objs))) as *mut ipahal_pkt_status_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).__parse_frag_pkt).unwrap_unchecked())(status, unparsed_status);
    } else {
        ((((*((((&raw mut (ipahal_pkt_status_objs))) as *mut ipahal_pkt_status_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).__parse_gen_pkt).unwrap_unchecked())(status, unparsed_status);
    }
    (*(status)).nat_type = ipa_hw_nat_type_to_nat_type((*(status)).nat_type);
    ipa_set_pkt_status_mask_v5_5(((ipa_gen_pkt_status_hw_v5_5::__bf_get_status_mask((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw_v5_5))) as u16), status);
}

// source line 1779
unsafe extern "C" fn ipa_pkt_status_parse_thin(mut unparsed_status: *const core::ffi::c_void, mut status: *mut ipahal_pkt_status_thin) {
    let mut hw_status: *mut ipa_pkt_status_hw = ((unparsed_status) as *mut ipa_pkt_status_hw);
    let mut is_ipv6: bool = ((if (((((ipa_gen_pkt_status_hw::__bf_get_status_mask((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw))) as i32)) & ((128 as i32)))) != 0 { (0 as i32) } else { (1 as i32) })) != 0;
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Parse Thin Status Packet\n\0".as_ptr()) as *const u8), ((b"ipa_pkt_status_parse_thin\0".as_ptr()) as *const u8), (1786 as i32));
            }
        }
    }
    (*(status)).metadata = ((ipa_gen_pkt_status_hw::__bf_get_metadata((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw))) as u32);
    (*(status)).endp_src_idx = ((ipa_gen_pkt_status_hw::__bf_get_endp_src_idx((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw))) as u8);
    (*(status)).ucp = (ipa_gen_pkt_status_hw::__bf_get_ucp((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw))) != 0;
    (*(status)).exception = pkt_status_parse_exception(is_ipv6, ipa_gen_pkt_status_hw::__bf_get_exception((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw)));
}

// source line 1802
unsafe extern "C" fn ipa_pkt_status_parse_thin_v5_0(mut unparsed_status: *const core::ffi::c_void, mut status: *mut ipahal_pkt_status_thin) {
    let mut hw_status: *mut ipa_pkt_status_hw_v5_0 = ((unparsed_status) as *mut ipa_pkt_status_hw_v5_0);
    let mut is_ipv6: bool = ((if (((((ipa_gen_pkt_status_hw_v5_0::__bf_get_status_mask((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw_v5_0))) as i32)) & ((128 as i32)))) != 0 { (0 as i32) } else { (1 as i32) })) != 0;
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Parse Thin Status Packet\n\0".as_ptr()) as *const u8), ((b"ipa_pkt_status_parse_thin_v5_0\0".as_ptr()) as *const u8), (1810 as i32));
            }
        }
    }
    (*(status)).metadata = ((ipa_gen_pkt_status_hw_v5_0::__bf_get_metadata((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw_v5_0))) as u32);
    (*(status)).endp_src_idx = ((ipa_gen_pkt_status_hw_v5_0::__bf_get_endp_src_idx((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw_v5_0))) as u8);
    (*(status)).ucp = (ipa_gen_pkt_status_hw_v5_0::__bf_get_ucp((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw_v5_0))) != 0;
    (*(status)).exception = pkt_status_parse_exception(is_ipv6, ipa_gen_pkt_status_hw_v5_0::__bf_get_exception((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw_v5_0)));
}

// source line 1826
unsafe extern "C" fn ipa_pkt_status_parse_thin_v5_5(mut unparsed_status: *const core::ffi::c_void, mut status: *mut ipahal_pkt_status_thin) {
    let mut hw_status: *mut ipa_pkt_status_hw_v5_5 = ((unparsed_status) as *mut ipa_pkt_status_hw_v5_5);
    let mut is_ipv6: bool = ((if (((((ipa_gen_pkt_status_hw_v5_5::__bf_get_status_mask((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw_v5_5))) as i32)) & ((128 as i32)))) != 0 { (0 as i32) } else { (1 as i32) })) != 0;
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Parse Thin Status Packet\n\0".as_ptr()) as *const u8), ((b"ipa_pkt_status_parse_thin_v5_5\0".as_ptr()) as *const u8), (1834 as i32));
            }
        }
    }
    (*(status)).metadata = ((ipa_gen_pkt_status_hw_v5_5::__bf_get_metadata((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw_v5_5))) as u32);
    (*(status)).endp_src_idx = ((ipa_gen_pkt_status_hw_v5_5::__bf_get_endp_src_idx((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw_v5_5))) as u8);
    (*(status)).ucp = (ipa_gen_pkt_status_hw_v5_5::__bf_get_ucp((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw_v5_5))) != 0;
    (*(status)).exception = pkt_status_parse_exception(is_ipv6, ipa_gen_pkt_status_hw_v5_5::__bf_get_exception((((&raw mut (*(hw_status)).ipa_pkt)) as *const ipa_gen_pkt_status_hw_v5_5)));
}

// source line 1847
unsafe extern "C" fn ipahal_pkt_status_init(mut ipa_hw_type: u32) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut zero_obj: ipahal_pkt_status_obj = core::mem::zeroed::<ipahal_pkt_status_obj>();
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Entry - HW_TYPE=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_pkt_status_init\0".as_ptr()) as *const u8), (1852 as i32), ipa_hw_type);
            }
        }
    }
    if ((((ipa_hw_type) < ((0 as u32)))) || (((ipa_hw_type) >= ((((26 as i32)) as u32))))) {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d invalid IPA HW type (%d)\n\0".as_ptr()) as *const u8), ((b"ipahal_pkt_status_init\0".as_ptr()) as *const u8), (1855 as i32), ipa_hw_type) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d invalid IPA HW type (%d)\n\0".as_ptr()) as *const u8), ((b"ipahal_pkt_status_init\0".as_ptr()) as *const u8), (1855 as i32), ipa_hw_type);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d invalid IPA HW type (%d)\n\0".as_ptr()) as *const u8), ((b"ipahal_pkt_status_init\0".as_ptr()) as *const u8), (1855 as i32), ipa_hw_type);
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    {
        {
        }
    }
    memset((((((&raw mut (zero_obj))) as *mut ipahal_pkt_status_obj)) as *mut core::ffi::c_void), (0 as i32), (40u64));
    {
        i = (10 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (ipa_hw_type))) { break '__kf_loop_1; }
            if (!((memcmp((((((((((&raw mut (ipahal_pkt_status_objs))) as *mut ipahal_pkt_status_obj)).wrapping_offset((((i).wrapping_add((1 as i32)))) as isize))) as *mut ipahal_pkt_status_obj)) as *const core::ffi::c_void), (((((&raw mut (zero_obj))) as *mut ipahal_pkt_status_obj)) as *const core::ffi::c_void), (40u64))) != 0)) {
                memcpy((((((((((&raw mut (ipahal_pkt_status_objs))) as *mut ipahal_pkt_status_obj)).wrapping_offset((((i).wrapping_add((1 as i32)))) as isize))) as *mut ipahal_pkt_status_obj)) as *mut core::ffi::c_void), (((((((((&raw mut (ipahal_pkt_status_objs))) as *mut ipahal_pkt_status_obj)).wrapping_offset((i) as isize))) as *mut ipahal_pkt_status_obj)) as *const core::ffi::c_void), (40u64));
            } else {
                if (!((((*((((&raw mut (ipahal_pkt_status_objs))) as *mut ipahal_pkt_status_obj)).wrapping_offset((((i).wrapping_add((1 as i32)))) as isize))).size) != 0)) {
                    {
                        { {
}
_printk(((b"\x013ipahal %s:%d Packet Status with zero size ipa_ver=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_pkt_status_init\0".as_ptr()) as *const u8), (1887 as i32), ((i).wrapping_add((1 as i32)))) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Packet Status with zero size ipa_ver=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_pkt_status_init\0".as_ptr()) as *const u8), (1887 as i32), ((i).wrapping_add((1 as i32))));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Packet Status with zero size ipa_ver=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_pkt_status_init\0".as_ptr()) as *const u8), (1887 as i32), ((i).wrapping_add((1 as i32))));
                            }
                        }
                    }
                    { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipahal_130();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
                }
                if (!((((*((((&raw mut (ipahal_pkt_status_objs))) as *mut ipahal_pkt_status_obj)).wrapping_offset((((i).wrapping_add((1 as i32)))) as isize))).parse).is_some())) {
                    {
                        { {
}
_printk(((b"\x013ipahal %s:%d Packet Status without Parse func ipa_ver=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_pkt_status_init\0".as_ptr()) as *const u8), (1893 as i32), ((i).wrapping_add((1 as i32)))) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Packet Status without Parse func ipa_ver=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_pkt_status_init\0".as_ptr()) as *const u8), (1893 as i32), ((i).wrapping_add((1 as i32))));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Packet Status without Parse func ipa_ver=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_pkt_status_init\0".as_ptr()) as *const u8), (1893 as i32), ((i).wrapping_add((1 as i32))));
                            }
                        }
                    }
                    { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipahal_131();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
                }
                if (!((((*((((&raw mut (ipahal_pkt_status_objs))) as *mut ipahal_pkt_status_obj)).wrapping_offset((((i).wrapping_add((1 as i32)))) as isize))).parse_thin).is_some())) {
                    {
                        { {
}
_printk(((b"\x013ipahal %s:%d Packet Status without Parse_thin func ipa_ver=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_pkt_status_init\0".as_ptr()) as *const u8), (1899 as i32), ((i).wrapping_add((1 as i32)))) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Packet Status without Parse_thin func ipa_ver=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_pkt_status_init\0".as_ptr()) as *const u8), (1899 as i32), ((i).wrapping_add((1 as i32))));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Packet Status without Parse_thin func ipa_ver=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_pkt_status_init\0".as_ptr()) as *const u8), (1899 as i32), ((i).wrapping_add((1 as i32))));
                            }
                        }
                    }
                    { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipahal_132();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
                }
                if (!((((*((((&raw mut (ipahal_pkt_status_objs))) as *mut ipahal_pkt_status_obj)).wrapping_offset((((i).wrapping_add((1 as i32)))) as isize))).__parse_gen_pkt).is_some())) {
                    {
                        { {
}
_printk(((b"\x013ipahal %s:%d Packet Status without parse_gen func ipa_ver=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_pkt_status_init\0".as_ptr()) as *const u8), (1905 as i32), ((i).wrapping_add((1 as i32)))) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Packet Status without parse_gen func ipa_ver=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_pkt_status_init\0".as_ptr()) as *const u8), (1905 as i32), ((i).wrapping_add((1 as i32))));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Packet Status without parse_gen func ipa_ver=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_pkt_status_init\0".as_ptr()) as *const u8), (1905 as i32), ((i).wrapping_add((1 as i32))));
                            }
                        }
                    }
                    { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipahal_133();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
                }
                if (!((((*((((&raw mut (ipahal_pkt_status_objs))) as *mut ipahal_pkt_status_obj)).wrapping_offset((((i).wrapping_add((1 as i32)))) as isize))).__parse_frag_pkt).is_some())) {
                    {
                        { {
}
_printk(((b"\x013ipahal %s:%d Packet Status without parse_frag func ipa_ver=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_pkt_status_init\0".as_ptr()) as *const u8), (1911 as i32), ((i).wrapping_add((1 as i32)))) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Packet Status without parse_frag func ipa_ver=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_pkt_status_init\0".as_ptr()) as *const u8), (1911 as i32), ((i).wrapping_add((1 as i32))));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Packet Status without parse_frag func ipa_ver=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_pkt_status_init\0".as_ptr()) as *const u8), (1911 as i32), ((i).wrapping_add((1 as i32))));
                            }
                        }
                    }
                    { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipahal_134();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
                }
            }
        }
    }
    return (0 as i32);
}

// source line 1923
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipahal_pkt_status_get_size() -> u32 {
    return ((*((((&raw mut (ipahal_pkt_status_objs))) as *mut ipahal_pkt_status_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).size;
}

// source line 1933
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipahal_pkt_status_parse(mut unparsed_status: *const core::ffi::c_void, mut status: *mut ipahal_pkt_status) {
    if (((!(!(unparsed_status).is_null()))) || ((!(!(status).is_null())))) {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d Input Error: unparsed_status=%pK status=%pK\n\0".as_ptr()) as *const u8), ((b"ipahal_pkt_status_parse\0".as_ptr()) as *const u8), (1938 as i32), unparsed_status, status) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Input Error: unparsed_status=%pK status=%pK\n\0".as_ptr()) as *const u8), ((b"ipahal_pkt_status_parse\0".as_ptr()) as *const u8), (1938 as i32), unparsed_status, status);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Input Error: unparsed_status=%pK status=%pK\n\0".as_ptr()) as *const u8), ((b"ipahal_pkt_status_parse\0".as_ptr()) as *const u8), (1938 as i32), unparsed_status, status);
                }
            }
        }
        return;
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Parse Status Packet\n\0".as_ptr()) as *const u8), ((b"ipahal_pkt_status_parse\0".as_ptr()) as *const u8), (1942 as i32));
            }
        }
    }
    memset(((status) as *mut core::ffi::c_void), (0 as i32), (96u64));
    ((((*((((&raw mut (ipahal_pkt_status_objs))) as *mut ipahal_pkt_status_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).parse).unwrap_unchecked())(unparsed_status, status);
}

// source line 1955
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipahal_pkt_status_parse_thin(mut unparsed_status: *const core::ffi::c_void, mut status: *mut ipahal_pkt_status_thin) {
    if (((!(!(unparsed_status).is_null()))) || ((!(!(status).is_null())))) {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d Input Error: unparsed_status=%pK status=%pK\n\0".as_ptr()) as *const u8), ((b"ipahal_pkt_status_parse_thin\0".as_ptr()) as *const u8), (1960 as i32), unparsed_status, status) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Input Error: unparsed_status=%pK status=%pK\n\0".as_ptr()) as *const u8), ((b"ipahal_pkt_status_parse_thin\0".as_ptr()) as *const u8), (1960 as i32), unparsed_status, status);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Input Error: unparsed_status=%pK status=%pK\n\0".as_ptr()) as *const u8), ((b"ipahal_pkt_status_parse_thin\0".as_ptr()) as *const u8), (1960 as i32), unparsed_status, status);
                }
            }
        }
        return;
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Parse_thin Status Packet\n\0".as_ptr()) as *const u8), ((b"ipahal_pkt_status_parse_thin\0".as_ptr()) as *const u8), (1963 as i32));
            }
        }
    }
    ((((*((((&raw mut (ipahal_pkt_status_objs))) as *mut ipahal_pkt_status_obj)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).parse_thin).unwrap_unchecked())(unparsed_status, status);
}

// source line 1972
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipahal_pkt_status_exception_str(mut exception: u32) -> *const u8 {
    if ((((exception) < ((0 as u32)))) || (((exception) >= ((((15 as i32)) as u32))))) {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d requested string of invalid pkt_status exception=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_pkt_status_exception_str\0".as_ptr()) as *const u8), (1978 as i32), exception) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d requested string of invalid pkt_status exception=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_pkt_status_exception_str\0".as_ptr()) as *const u8), (1978 as i32), exception);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d requested string of invalid pkt_status exception=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_pkt_status_exception_str\0".as_ptr()) as *const u8), (1978 as i32), exception);
                }
            }
        }
        return ((b"Invalid PKT_STATUS_EXCEPTION\0".as_ptr()) as *const u8);
    }
    return (*((((&raw mut (ipahal_pkt_status_exception_to_str))) as *mut *const u8)).wrapping_offset((exception) as isize));
}

// source line 1986
unsafe extern "C" fn ipahal_debugfs_init() {
    '__lbl_fail: {
        (*(ipahal_ctx)).dent = debugfs_create_dir(((b"ipahal\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry));
        if (((!(!((*(ipahal_ctx)).dent).is_null()))) || ((((__kforge_is_err((((*(ipahal_ctx)).dent) as *const core::ffi::c_void))) as i32)) != 0)) {
            {
                { {
}
_printk(((b"\x013ipahal %s:%d fail to create ipahal debugfs folder\n\0".as_ptr()) as *const u8), ((b"ipahal_debugfs_init\0".as_ptr()) as *const u8), (1990 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d fail to create ipahal debugfs folder\n\0".as_ptr()) as *const u8), ((b"ipahal_debugfs_init\0".as_ptr()) as *const u8), (1990 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d fail to create ipahal debugfs folder\n\0".as_ptr()) as *const u8), ((b"ipahal_debugfs_init\0".as_ptr()) as *const u8), (1990 as i32));
                    }
                }
            }
            break '__lbl_fail;
        }
        return;
    } // label: fail
    debugfs_remove((*(ipahal_ctx)).dent);
    (*(ipahal_ctx)).dent = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
}

// source line 2000
unsafe extern "C" fn ipahal_debugfs_remove() {
    if (!(!(ipahal_ctx).is_null())) {
        return;
    }
    if __kforge_is_err((((*(ipahal_ctx)).dent) as *const core::ffi::c_void)) {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d ipahal debugfs folder was not created\n\0".as_ptr()) as *const u8), ((b"ipahal_debugfs_remove\0".as_ptr()) as *const u8), (2006 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d ipahal debugfs folder was not created\n\0".as_ptr()) as *const u8), ((b"ipahal_debugfs_remove\0".as_ptr()) as *const u8), (2006 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d ipahal debugfs folder was not created\n\0".as_ptr()) as *const u8), ((b"ipahal_debugfs_remove\0".as_ptr()) as *const u8), (2006 as i32));
                }
            }
        }
        return;
    }
    debugfs_remove((*(ipahal_ctx)).dent);
}

// source line 2025
unsafe extern "C" fn ipahal_cp_hdr_to_hw_buff_v3(mut base: *mut core::ffi::c_void, mut offset: u32, mut hdr: *mut u8, mut hdr_len: u32) {
    memcpy((((base) as *mut u8).wrapping_offset((offset) as isize) as *mut core::ffi::c_void), ((hdr) as *const core::ffi::c_void), ((hdr_len) as u64));
}

// source line 2053
unsafe extern "C" fn ipahal_cp_proc_ctx_to_hw_buff_v3(mut r#type: u32, mut base: *mut core::ffi::c_void, mut offset: u32, mut hdr_len: u32, mut hdr_base_addr: u64, mut offset_entry: *mut ipa_hdr_offset_entry, mut l2tp_params: *mut ipa_l2tp_hdr_proc_ctx_params, mut eogre_params: *mut ipa_eogre_hdr_proc_ctx_params, mut generic_params: *mut ipa_eth_II_to_eth_II_ex_procparams, mut is_64: bool) -> i32 {
    let mut hdr_addr: u64 = 0 as u64;
    if ((r#type) == ((0 as u32))) {
        let mut ctx: *mut ipa_hw_hdr_proc_ctx_add_hdr_seq = (((((base) as *mut u8).wrapping_offset((offset) as isize) as *mut core::ffi::c_void)) as *mut ipa_hw_hdr_proc_ctx_add_hdr_seq);
        ipa_hw_hdr_proc_ctx_tlv::__bf_set_type((((&raw mut ((*(ctx)).hdr_add).tlv)) as *mut ipa_hw_hdr_proc_ctx_tlv), (((1 as i32)) as u32));
        ipa_hw_hdr_proc_ctx_tlv::__bf_set_length((((&raw mut ((*(ctx)).hdr_add).tlv)) as *mut ipa_hw_hdr_proc_ctx_tlv), (((2 as i32)) as u32));
        ipa_hw_hdr_proc_ctx_tlv::__bf_set_value((((&raw mut ((*(ctx)).hdr_add).tlv)) as *mut ipa_hw_hdr_proc_ctx_tlv), hdr_len);
        hdr_addr = ((hdr_base_addr).wrapping_add((((*(offset_entry)).offset) as u64)));
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d header address 0x%llx\n\0".as_ptr()) as *const u8), ((b"ipahal_cp_proc_ctx_to_hw_buff_v3\0".as_ptr()) as *const u8), (2074 as i32), hdr_addr);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d header address 0x%llx\n\0".as_ptr()) as *const u8), ((b"ipahal_cp_proc_ctx_to_hw_buff_v3\0".as_ptr()) as *const u8), (2074 as i32), hdr_addr);
                }
            }
        }
        {
            ((*(ctx)).hdr_add).hdr_addr = ((((hdr_addr) & ((((4294967295 as u32)) as u64)))) as u32);
            ((*(ctx)).hdr_add).hdr_addr_hi = ((((((hdr_addr) >> (((16 as i32)) as u32))) >> (((16 as i32)) as u32))) as u32);
        }
        if (!(is_64)) {
            ((*(ctx)).hdr_add).hdr_addr_hi = (0 as u32);
        }
        ipa_hw_hdr_proc_ctx_tlv::__bf_set_type((((&raw mut (*(ctx)).end)) as *mut ipa_hw_hdr_proc_ctx_tlv), (0 as u32));
        ipa_hw_hdr_proc_ctx_tlv::__bf_set_length((((&raw mut (*(ctx)).end)) as *mut ipa_hw_hdr_proc_ctx_tlv), (0 as u32));
        ipa_hw_hdr_proc_ctx_tlv::__bf_set_value((((&raw mut (*(ctx)).end)) as *mut ipa_hw_hdr_proc_ctx_tlv), (0 as u32));
    } else {
        if ((((r#type) == ((((5 as i32)) as u32)))) || (((r#type) == ((((8 as i32)) as u32))))) {
            let mut ctx: *mut ipa_hw_hdr_proc_ctx_add_l2tp_hdr_cmd_seq = (((((base) as *mut u8).wrapping_offset((offset) as isize) as *mut core::ffi::c_void)) as *mut ipa_hw_hdr_proc_ctx_add_l2tp_hdr_cmd_seq);
            ipa_hw_hdr_proc_ctx_tlv::__bf_set_type((((&raw mut ((*(ctx)).hdr_add).tlv)) as *mut ipa_hw_hdr_proc_ctx_tlv), (((1 as i32)) as u32));
            ipa_hw_hdr_proc_ctx_tlv::__bf_set_length((((&raw mut ((*(ctx)).hdr_add).tlv)) as *mut ipa_hw_hdr_proc_ctx_tlv), (((2 as i32)) as u32));
            ipa_hw_hdr_proc_ctx_tlv::__bf_set_value((((&raw mut ((*(ctx)).hdr_add).tlv)) as *mut ipa_hw_hdr_proc_ctx_tlv), hdr_len);
            hdr_addr = ((hdr_base_addr).wrapping_add((((*(offset_entry)).offset) as u64)));
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d header address 0x%llx\n\0".as_ptr()) as *const u8), ((b"ipahal_cp_proc_ctx_to_hw_buff_v3\0".as_ptr()) as *const u8), (2093 as i32), hdr_addr);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d header address 0x%llx\n\0".as_ptr()) as *const u8), ((b"ipahal_cp_proc_ctx_to_hw_buff_v3\0".as_ptr()) as *const u8), (2093 as i32), hdr_addr);
                    }
                }
            }
            {
                ((*(ctx)).hdr_add).hdr_addr = ((((hdr_addr) & ((((4294967295 as u32)) as u64)))) as u32);
                ((*(ctx)).hdr_add).hdr_addr_hi = ((((((hdr_addr) >> (((16 as i32)) as u32))) >> (((16 as i32)) as u32))) as u32);
            }
            if (!(is_64)) {
                ((*(ctx)).hdr_add).hdr_addr_hi = (0 as u32);
            }
            ipa_hw_hdr_proc_ctx_tlv::__bf_set_type((((&raw mut ((*(ctx)).l2tp_params).tlv)) as *mut ipa_hw_hdr_proc_ctx_tlv), (((3 as i32)) as u32));
            ipa_hw_hdr_proc_ctx_tlv::__bf_set_length((((&raw mut ((*(ctx)).l2tp_params).tlv)) as *mut ipa_hw_hdr_proc_ctx_tlv), (((1 as i32)) as u32));
            if ((r#type) == ((((5 as i32)) as u32))) {
                ipa_hw_hdr_proc_ctx_tlv::__bf_set_value((((&raw mut ((*(ctx)).l2tp_params).tlv)) as *mut ipa_hw_hdr_proc_ctx_tlv), (((10 as i32)) as u32));
            } else {
                ipa_hw_hdr_proc_ctx_tlv::__bf_set_value((((&raw mut ((*(ctx)).l2tp_params).tlv)) as *mut ipa_hw_hdr_proc_ctx_tlv), (((12 as i32)) as u32));
            }
            ipa_l2tp_header_add_procparams::__bf_set_second_pass((((&raw mut ((*(ctx)).l2tp_params).l2tp_params)) as *mut ipa_l2tp_header_add_procparams), ipa_l2tp_header_add_procparams::__bf_get_second_pass((((&raw mut (*(l2tp_params)).hdr_add_param)) as *const ipa_l2tp_header_add_procparams)));
            ipa_l2tp_header_add_procparams::__bf_set_eth_hdr_retained((((&raw mut ((*(ctx)).l2tp_params).l2tp_params)) as *mut ipa_l2tp_header_add_procparams), ipa_l2tp_header_add_procparams::__bf_get_eth_hdr_retained((((&raw mut (*(l2tp_params)).hdr_add_param)) as *const ipa_l2tp_header_add_procparams)));
            ipa_l2tp_header_add_procparams::__bf_set_input_ip_version((((&raw mut ((*(ctx)).l2tp_params).l2tp_params)) as *mut ipa_l2tp_header_add_procparams), ipa_l2tp_header_add_procparams::__bf_get_input_ip_version((((&raw mut (*(l2tp_params)).hdr_add_param)) as *const ipa_l2tp_header_add_procparams)));
            ipa_l2tp_header_add_procparams::__bf_set_output_ip_version((((&raw mut ((*(ctx)).l2tp_params).l2tp_params)) as *mut ipa_l2tp_header_add_procparams), ipa_l2tp_header_add_procparams::__bf_get_output_ip_version((((&raw mut (*(l2tp_params)).hdr_add_param)) as *const ipa_l2tp_header_add_procparams)));
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d command id %d\n\0".as_ptr()) as *const u8), ((b"ipahal_cp_proc_ctx_to_hw_buff_v3\0".as_ptr()) as *const u8), (2115 as i32), ((ipa_hw_hdr_proc_ctx_tlv::__bf_get_value((((&raw mut ((*(ctx)).l2tp_params).tlv)) as *const ipa_hw_hdr_proc_ctx_tlv))) as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d command id %d\n\0".as_ptr()) as *const u8), ((b"ipahal_cp_proc_ctx_to_hw_buff_v3\0".as_ptr()) as *const u8), (2115 as i32), ((ipa_hw_hdr_proc_ctx_tlv::__bf_get_value((((&raw mut ((*(ctx)).l2tp_params).tlv)) as *const ipa_hw_hdr_proc_ctx_tlv))) as i32));
                    }
                }
            }
            ipa_hw_hdr_proc_ctx_tlv::__bf_set_type((((&raw mut (*(ctx)).end)) as *mut ipa_hw_hdr_proc_ctx_tlv), (0 as u32));
            ipa_hw_hdr_proc_ctx_tlv::__bf_set_length((((&raw mut (*(ctx)).end)) as *mut ipa_hw_hdr_proc_ctx_tlv), (0 as u32));
            ipa_hw_hdr_proc_ctx_tlv::__bf_set_value((((&raw mut (*(ctx)).end)) as *mut ipa_hw_hdr_proc_ctx_tlv), (0 as u32));
        } else {
            if ((r#type) == ((((6 as i32)) as u32))) {
                let mut ctx: *mut ipa_hw_hdr_proc_ctx_remove_l2tp_hdr_cmd_seq = (((((base) as *mut u8).wrapping_offset((offset) as isize) as *mut core::ffi::c_void)) as *mut ipa_hw_hdr_proc_ctx_remove_l2tp_hdr_cmd_seq);
                ipa_hw_hdr_proc_ctx_tlv::__bf_set_type((((&raw mut ((*(ctx)).hdr_add).tlv)) as *mut ipa_hw_hdr_proc_ctx_tlv), (((1 as i32)) as u32));
                ipa_hw_hdr_proc_ctx_tlv::__bf_set_length((((&raw mut ((*(ctx)).hdr_add).tlv)) as *mut ipa_hw_hdr_proc_ctx_tlv), (((2 as i32)) as u32));
                ipa_hw_hdr_proc_ctx_tlv::__bf_set_value((((&raw mut ((*(ctx)).hdr_add).tlv)) as *mut ipa_hw_hdr_proc_ctx_tlv), hdr_len);
                hdr_addr = ((hdr_base_addr).wrapping_add((((*(offset_entry)).offset) as u64)));
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d header address 0x%llx length %d\n\0".as_ptr()) as *const u8), ((b"ipahal_cp_proc_ctx_to_hw_buff_v3\0".as_ptr()) as *const u8), (2129 as i32), hdr_addr, ((ipa_hw_hdr_proc_ctx_tlv::__bf_get_value((((&raw mut ((*(ctx)).hdr_add).tlv)) as *const ipa_hw_hdr_proc_ctx_tlv))) as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d header address 0x%llx length %d\n\0".as_ptr()) as *const u8), ((b"ipahal_cp_proc_ctx_to_hw_buff_v3\0".as_ptr()) as *const u8), (2129 as i32), hdr_addr, ((ipa_hw_hdr_proc_ctx_tlv::__bf_get_value((((&raw mut ((*(ctx)).hdr_add).tlv)) as *const ipa_hw_hdr_proc_ctx_tlv))) as i32));
                        }
                    }
                }
                {
                    ((*(ctx)).hdr_add).hdr_addr = ((((hdr_addr) & ((((4294967295 as u32)) as u64)))) as u32);
                    ((*(ctx)).hdr_add).hdr_addr_hi = ((((((hdr_addr) >> (((16 as i32)) as u32))) >> (((16 as i32)) as u32))) as u32);
                }
                if (!(is_64)) {
                    ((*(ctx)).hdr_add).hdr_addr_hi = (0 as u32);
                }
                ipa_hw_hdr_proc_ctx_tlv::__bf_set_type((((&raw mut ((*(ctx)).l2tp_params).tlv)) as *mut ipa_hw_hdr_proc_ctx_tlv), (((3 as i32)) as u32));
                ipa_hw_hdr_proc_ctx_tlv::__bf_set_length((((&raw mut ((*(ctx)).l2tp_params).tlv)) as *mut ipa_hw_hdr_proc_ctx_tlv), (((1 as i32)) as u32));
                ipa_hw_hdr_proc_ctx_tlv::__bf_set_value((((&raw mut ((*(ctx)).l2tp_params).tlv)) as *mut ipa_hw_hdr_proc_ctx_tlv), (((11 as i32)) as u32));
                ipa_l2tp_header_remove_procparams::__bf_set_hdr_len_remove((((&raw mut ((*(ctx)).l2tp_params).l2tp_params)) as *mut ipa_l2tp_header_remove_procparams), ipa_l2tp_header_remove_procparams::__bf_get_hdr_len_remove((((&raw mut (*(l2tp_params)).hdr_remove_param)) as *const ipa_l2tp_header_remove_procparams)));
                ipa_l2tp_header_remove_procparams::__bf_set_eth_hdr_retained((((&raw mut ((*(ctx)).l2tp_params).l2tp_params)) as *mut ipa_l2tp_header_remove_procparams), ipa_l2tp_header_remove_procparams::__bf_get_eth_hdr_retained((((&raw mut (*(l2tp_params)).hdr_remove_param)) as *const ipa_l2tp_header_remove_procparams)));
                ipa_l2tp_header_remove_procparams::__bf_set_hdr_ofst_pkt_size_valid((((&raw mut ((*(ctx)).l2tp_params).l2tp_params)) as *mut ipa_l2tp_header_remove_procparams), ipa_l2tp_header_remove_procparams::__bf_get_hdr_ofst_pkt_size_valid((((&raw mut (*(l2tp_params)).hdr_remove_param)) as *const ipa_l2tp_header_remove_procparams)));
                ipa_l2tp_header_remove_procparams::__bf_set_hdr_ofst_pkt_size((((&raw mut ((*(ctx)).l2tp_params).l2tp_params)) as *mut ipa_l2tp_header_remove_procparams), ipa_l2tp_header_remove_procparams::__bf_get_hdr_ofst_pkt_size((((&raw mut (*(l2tp_params)).hdr_remove_param)) as *const ipa_l2tp_header_remove_procparams)));
                ipa_l2tp_header_remove_procparams::__bf_set_hdr_endianness((((&raw mut ((*(ctx)).l2tp_params).l2tp_params)) as *mut ipa_l2tp_header_remove_procparams), ipa_l2tp_header_remove_procparams::__bf_get_hdr_endianness((((&raw mut (*(l2tp_params)).hdr_remove_param)) as *const ipa_l2tp_header_remove_procparams)));
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d hdr ofst valid: %d, hdr ofst pkt size: %d\n\0".as_ptr()) as *const u8), ((b"ipahal_cp_proc_ctx_to_hw_buff_v3\0".as_ptr()) as *const u8), (2150 as i32), ((ipa_l2tp_header_remove_procparams::__bf_get_hdr_ofst_pkt_size_valid((((&raw mut ((*(ctx)).l2tp_params).l2tp_params)) as *const ipa_l2tp_header_remove_procparams))) as i32), ((ipa_l2tp_header_remove_procparams::__bf_get_hdr_ofst_pkt_size((((&raw mut ((*(ctx)).l2tp_params).l2tp_params)) as *const ipa_l2tp_header_remove_procparams))) as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d hdr ofst valid: %d, hdr ofst pkt size: %d\n\0".as_ptr()) as *const u8), ((b"ipahal_cp_proc_ctx_to_hw_buff_v3\0".as_ptr()) as *const u8), (2150 as i32), ((ipa_l2tp_header_remove_procparams::__bf_get_hdr_ofst_pkt_size_valid((((&raw mut ((*(ctx)).l2tp_params).l2tp_params)) as *const ipa_l2tp_header_remove_procparams))) as i32), ((ipa_l2tp_header_remove_procparams::__bf_get_hdr_ofst_pkt_size((((&raw mut ((*(ctx)).l2tp_params).l2tp_params)) as *const ipa_l2tp_header_remove_procparams))) as i32));
                        }
                    }
                }
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d endianness: %d\n\0".as_ptr()) as *const u8), ((b"ipahal_cp_proc_ctx_to_hw_buff_v3\0".as_ptr()) as *const u8), (2152 as i32), ((ipa_l2tp_header_remove_procparams::__bf_get_hdr_endianness((((&raw mut ((*(ctx)).l2tp_params).l2tp_params)) as *const ipa_l2tp_header_remove_procparams))) as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d endianness: %d\n\0".as_ptr()) as *const u8), ((b"ipahal_cp_proc_ctx_to_hw_buff_v3\0".as_ptr()) as *const u8), (2152 as i32), ((ipa_l2tp_header_remove_procparams::__bf_get_hdr_endianness((((&raw mut ((*(ctx)).l2tp_params).l2tp_params)) as *const ipa_l2tp_header_remove_procparams))) as i32));
                        }
                    }
                }
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d command id %d\n\0".as_ptr()) as *const u8), ((b"ipahal_cp_proc_ctx_to_hw_buff_v3\0".as_ptr()) as *const u8), (2154 as i32), ((ipa_hw_hdr_proc_ctx_tlv::__bf_get_value((((&raw mut ((*(ctx)).l2tp_params).tlv)) as *const ipa_hw_hdr_proc_ctx_tlv))) as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d command id %d\n\0".as_ptr()) as *const u8), ((b"ipahal_cp_proc_ctx_to_hw_buff_v3\0".as_ptr()) as *const u8), (2154 as i32), ((ipa_hw_hdr_proc_ctx_tlv::__bf_get_value((((&raw mut ((*(ctx)).l2tp_params).tlv)) as *const ipa_hw_hdr_proc_ctx_tlv))) as i32));
                        }
                    }
                }
                ipa_hw_hdr_proc_ctx_tlv::__bf_set_type((((&raw mut (*(ctx)).end)) as *mut ipa_hw_hdr_proc_ctx_tlv), (0 as u32));
                ipa_hw_hdr_proc_ctx_tlv::__bf_set_length((((&raw mut (*(ctx)).end)) as *mut ipa_hw_hdr_proc_ctx_tlv), (0 as u32));
                ipa_hw_hdr_proc_ctx_tlv::__bf_set_value((((&raw mut (*(ctx)).end)) as *mut ipa_hw_hdr_proc_ctx_tlv), (0 as u32));
            } else {
                if ((r#type) == ((((9 as i32)) as u32))) {
                    let mut ctx: *mut ipa_hw_hdr_proc_ctx_remove_l2tp_hdr_cmd_seq = (((((base) as *mut u8).wrapping_offset((offset) as isize) as *mut core::ffi::c_void)) as *mut ipa_hw_hdr_proc_ctx_remove_l2tp_hdr_cmd_seq);
                    ipa_hw_hdr_proc_ctx_tlv::__bf_set_type((((&raw mut ((*(ctx)).hdr_add).tlv)) as *mut ipa_hw_hdr_proc_ctx_tlv), (((1 as i32)) as u32));
                    ipa_hw_hdr_proc_ctx_tlv::__bf_set_length((((&raw mut ((*(ctx)).hdr_add).tlv)) as *mut ipa_hw_hdr_proc_ctx_tlv), (((2 as i32)) as u32));
                    if (ipa_l2tp_header_remove_procparams::__bf_get_eth_hdr_retained((((&raw mut (*(l2tp_params)).hdr_remove_param)) as *const ipa_l2tp_header_remove_procparams))) != 0 {
                        ipa_hw_hdr_proc_ctx_tlv::__bf_set_value((((&raw mut ((*(ctx)).hdr_add).tlv)) as *mut ipa_hw_hdr_proc_ctx_tlv), hdr_len);
                        hdr_addr = ((hdr_base_addr).wrapping_add((((*(offset_entry)).offset) as u64)));
                        {
                            (0 as i32);
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d header address 0x%llx length %d\n\0".as_ptr()) as *const u8), ((b"ipahal_cp_proc_ctx_to_hw_buff_v3\0".as_ptr()) as *const u8), (2169 as i32), hdr_addr, ((ipa_hw_hdr_proc_ctx_tlv::__bf_get_value((((&raw mut ((*(ctx)).hdr_add).tlv)) as *const ipa_hw_hdr_proc_ctx_tlv))) as i32));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d header address 0x%llx length %d\n\0".as_ptr()) as *const u8), ((b"ipahal_cp_proc_ctx_to_hw_buff_v3\0".as_ptr()) as *const u8), (2169 as i32), hdr_addr, ((ipa_hw_hdr_proc_ctx_tlv::__bf_get_value((((&raw mut ((*(ctx)).hdr_add).tlv)) as *const ipa_hw_hdr_proc_ctx_tlv))) as i32));
                                }
                            }
                        }
                        {
                            ((*(ctx)).hdr_add).hdr_addr = ((((hdr_addr) & ((((4294967295 as u32)) as u64)))) as u32);
                            ((*(ctx)).hdr_add).hdr_addr_hi = ((((((hdr_addr) >> (((16 as i32)) as u32))) >> (((16 as i32)) as u32))) as u32);
                        }
                        if (!(is_64)) {
                            ((*(ctx)).hdr_add).hdr_addr_hi = (0 as u32);
                        }
                    } else {
                        ipa_hw_hdr_proc_ctx_tlv::__bf_set_value((((&raw mut ((*(ctx)).hdr_add).tlv)) as *mut ipa_hw_hdr_proc_ctx_tlv), (0 as u32));
                    }
                    ipa_hw_hdr_proc_ctx_tlv::__bf_set_type((((&raw mut ((*(ctx)).l2tp_params).tlv)) as *mut ipa_hw_hdr_proc_ctx_tlv), (((3 as i32)) as u32));
                    ipa_hw_hdr_proc_ctx_tlv::__bf_set_length((((&raw mut ((*(ctx)).l2tp_params).tlv)) as *mut ipa_hw_hdr_proc_ctx_tlv), (((1 as i32)) as u32));
                    ipa_hw_hdr_proc_ctx_tlv::__bf_set_value((((&raw mut ((*(ctx)).l2tp_params).tlv)) as *mut ipa_hw_hdr_proc_ctx_tlv), (((13 as i32)) as u32));
                    ipa_l2tp_header_remove_procparams::__bf_set_hdr_len_remove((((&raw mut ((*(ctx)).l2tp_params).l2tp_params)) as *mut ipa_l2tp_header_remove_procparams), ipa_l2tp_header_remove_procparams::__bf_get_hdr_len_remove((((&raw mut (*(l2tp_params)).hdr_remove_param)) as *const ipa_l2tp_header_remove_procparams)));
                    ipa_l2tp_header_remove_procparams::__bf_set_eth_hdr_retained((((&raw mut ((*(ctx)).l2tp_params).l2tp_params)) as *mut ipa_l2tp_header_remove_procparams), ipa_l2tp_header_remove_procparams::__bf_get_eth_hdr_retained((((&raw mut (*(l2tp_params)).hdr_remove_param)) as *const ipa_l2tp_header_remove_procparams)));
                    ipa_l2tp_header_remove_procparams::__bf_set_hdr_ofst_pkt_size_valid((((&raw mut ((*(ctx)).l2tp_params).l2tp_params)) as *mut ipa_l2tp_header_remove_procparams), ipa_l2tp_header_remove_procparams::__bf_get_hdr_ofst_pkt_size_valid((((&raw mut (*(l2tp_params)).hdr_remove_param)) as *const ipa_l2tp_header_remove_procparams)));
                    ipa_l2tp_header_remove_procparams::__bf_set_hdr_ofst_pkt_size((((&raw mut ((*(ctx)).l2tp_params).l2tp_params)) as *mut ipa_l2tp_header_remove_procparams), ipa_l2tp_header_remove_procparams::__bf_get_hdr_ofst_pkt_size((((&raw mut (*(l2tp_params)).hdr_remove_param)) as *const ipa_l2tp_header_remove_procparams)));
                    ipa_l2tp_header_remove_procparams::__bf_set_hdr_endianness((((&raw mut ((*(ctx)).l2tp_params).l2tp_params)) as *mut ipa_l2tp_header_remove_procparams), ipa_l2tp_header_remove_procparams::__bf_get_hdr_endianness((((&raw mut (*(l2tp_params)).hdr_remove_param)) as *const ipa_l2tp_header_remove_procparams)));
                    {
                        (0 as i32);
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d hdr ofst valid: %d, hdr ofst pkt size: %d\n\0".as_ptr()) as *const u8), ((b"ipahal_cp_proc_ctx_to_hw_buff_v3\0".as_ptr()) as *const u8), (2193 as i32), ((ipa_l2tp_header_remove_procparams::__bf_get_hdr_ofst_pkt_size_valid((((&raw mut ((*(ctx)).l2tp_params).l2tp_params)) as *const ipa_l2tp_header_remove_procparams))) as i32), ((ipa_l2tp_header_remove_procparams::__bf_get_hdr_ofst_pkt_size((((&raw mut ((*(ctx)).l2tp_params).l2tp_params)) as *const ipa_l2tp_header_remove_procparams))) as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d hdr ofst valid: %d, hdr ofst pkt size: %d\n\0".as_ptr()) as *const u8), ((b"ipahal_cp_proc_ctx_to_hw_buff_v3\0".as_ptr()) as *const u8), (2193 as i32), ((ipa_l2tp_header_remove_procparams::__bf_get_hdr_ofst_pkt_size_valid((((&raw mut ((*(ctx)).l2tp_params).l2tp_params)) as *const ipa_l2tp_header_remove_procparams))) as i32), ((ipa_l2tp_header_remove_procparams::__bf_get_hdr_ofst_pkt_size((((&raw mut ((*(ctx)).l2tp_params).l2tp_params)) as *const ipa_l2tp_header_remove_procparams))) as i32));
                            }
                        }
                    }
                    {
                        (0 as i32);
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d endianness: %d\n\0".as_ptr()) as *const u8), ((b"ipahal_cp_proc_ctx_to_hw_buff_v3\0".as_ptr()) as *const u8), (2195 as i32), ((ipa_l2tp_header_remove_procparams::__bf_get_hdr_endianness((((&raw mut ((*(ctx)).l2tp_params).l2tp_params)) as *const ipa_l2tp_header_remove_procparams))) as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d endianness: %d\n\0".as_ptr()) as *const u8), ((b"ipahal_cp_proc_ctx_to_hw_buff_v3\0".as_ptr()) as *const u8), (2195 as i32), ((ipa_l2tp_header_remove_procparams::__bf_get_hdr_endianness((((&raw mut ((*(ctx)).l2tp_params).l2tp_params)) as *const ipa_l2tp_header_remove_procparams))) as i32));
                            }
                        }
                    }
                    {
                        (0 as i32);
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d command id %d\n\0".as_ptr()) as *const u8), ((b"ipahal_cp_proc_ctx_to_hw_buff_v3\0".as_ptr()) as *const u8), (2197 as i32), ((ipa_hw_hdr_proc_ctx_tlv::__bf_get_value((((&raw mut ((*(ctx)).l2tp_params).tlv)) as *const ipa_hw_hdr_proc_ctx_tlv))) as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d command id %d\n\0".as_ptr()) as *const u8), ((b"ipahal_cp_proc_ctx_to_hw_buff_v3\0".as_ptr()) as *const u8), (2197 as i32), ((ipa_hw_hdr_proc_ctx_tlv::__bf_get_value((((&raw mut ((*(ctx)).l2tp_params).tlv)) as *const ipa_hw_hdr_proc_ctx_tlv))) as i32));
                            }
                        }
                    }
                    ipa_hw_hdr_proc_ctx_tlv::__bf_set_type((((&raw mut (*(ctx)).end)) as *mut ipa_hw_hdr_proc_ctx_tlv), (0 as u32));
                    ipa_hw_hdr_proc_ctx_tlv::__bf_set_length((((&raw mut (*(ctx)).end)) as *mut ipa_hw_hdr_proc_ctx_tlv), (0 as u32));
                    ipa_hw_hdr_proc_ctx_tlv::__bf_set_value((((&raw mut (*(ctx)).end)) as *mut ipa_hw_hdr_proc_ctx_tlv), (0 as u32));
                } else {
                    if ((r#type) == ((((7 as i32)) as u32))) {
                        let mut ctx: *mut ipa_hw_hdr_proc_ctx_add_hdr_cmd_seq_ex = (((((base) as *mut u8).wrapping_offset((offset) as isize) as *mut core::ffi::c_void)) as *mut ipa_hw_hdr_proc_ctx_add_hdr_cmd_seq_ex);
                        ipa_hw_hdr_proc_ctx_tlv::__bf_set_type((((&raw mut ((*(ctx)).hdr_add).tlv)) as *mut ipa_hw_hdr_proc_ctx_tlv), (((1 as i32)) as u32));
                        ipa_hw_hdr_proc_ctx_tlv::__bf_set_length((((&raw mut ((*(ctx)).hdr_add).tlv)) as *mut ipa_hw_hdr_proc_ctx_tlv), (((2 as i32)) as u32));
                        ipa_hw_hdr_proc_ctx_tlv::__bf_set_value((((&raw mut ((*(ctx)).hdr_add).tlv)) as *mut ipa_hw_hdr_proc_ctx_tlv), hdr_len);
                        hdr_addr = ((hdr_base_addr).wrapping_add((((*(offset_entry)).offset) as u64)));
                        {
                            (0 as i32);
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d header address 0x%x\n\0".as_ptr()) as *const u8), ((b"ipahal_cp_proc_ctx_to_hw_buff_v3\0".as_ptr()) as *const u8), (2212 as i32), ((*(ctx)).hdr_add).hdr_addr);
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d header address 0x%x\n\0".as_ptr()) as *const u8), ((b"ipahal_cp_proc_ctx_to_hw_buff_v3\0".as_ptr()) as *const u8), (2212 as i32), ((*(ctx)).hdr_add).hdr_addr);
                                }
                            }
                        }
                        {
                            ((*(ctx)).hdr_add).hdr_addr = ((((hdr_addr) & ((((4294967295 as u32)) as u64)))) as u32);
                            ((*(ctx)).hdr_add).hdr_addr_hi = ((((((hdr_addr) >> (((16 as i32)) as u32))) >> (((16 as i32)) as u32))) as u32);
                        }
                        if (!(is_64)) {
                            ((*(ctx)).hdr_add).hdr_addr_hi = (0 as u32);
                        }
                        ipa_hw_hdr_proc_ctx_tlv::__bf_set_type((((&raw mut ((*(ctx)).hdr_add_ex).tlv)) as *mut ipa_hw_hdr_proc_ctx_tlv), (((3 as i32)) as u32));
                        ipa_hw_hdr_proc_ctx_tlv::__bf_set_length((((&raw mut ((*(ctx)).hdr_add_ex).tlv)) as *mut ipa_hw_hdr_proc_ctx_tlv), (((1 as i32)) as u32));
                        ipa_hw_hdr_proc_ctx_tlv::__bf_set_value((((&raw mut ((*(ctx)).hdr_add_ex).tlv)) as *mut ipa_hw_hdr_proc_ctx_tlv), (((14 as i32)) as u32));
                        ipa_eth_II_to_eth_II_ex_procparams::__bf_set_input_ethhdr_negative_offset((((&raw mut ((*(ctx)).hdr_add_ex).params)) as *mut ipa_eth_II_to_eth_II_ex_procparams), ipa_eth_II_to_eth_II_ex_procparams::__bf_get_input_ethhdr_negative_offset(((generic_params) as *const ipa_eth_II_to_eth_II_ex_procparams)));
                        ipa_eth_II_to_eth_II_ex_procparams::__bf_set_output_ethhdr_negative_offset((((&raw mut ((*(ctx)).hdr_add_ex).params)) as *mut ipa_eth_II_to_eth_II_ex_procparams), ipa_eth_II_to_eth_II_ex_procparams::__bf_get_output_ethhdr_negative_offset(((generic_params) as *const ipa_eth_II_to_eth_II_ex_procparams)));
                        ipa_eth_II_to_eth_II_ex_procparams::__bf_set_reserved((((&raw mut ((*(ctx)).hdr_add_ex).params)) as *mut ipa_eth_II_to_eth_II_ex_procparams), (0 as u32));
                        ipa_hw_hdr_proc_ctx_tlv::__bf_set_type((((&raw mut (*(ctx)).end)) as *mut ipa_hw_hdr_proc_ctx_tlv), (0 as u32));
                        ipa_hw_hdr_proc_ctx_tlv::__bf_set_length((((&raw mut (*(ctx)).end)) as *mut ipa_hw_hdr_proc_ctx_tlv), (0 as u32));
                        ipa_hw_hdr_proc_ctx_tlv::__bf_set_value((((&raw mut (*(ctx)).end)) as *mut ipa_hw_hdr_proc_ctx_tlv), (0 as u32));
                    } else {
                        if ((r#type) == ((((11 as i32)) as u32))) {
                            let mut ctx: *mut ipa_hw_hdr_proc_ctx_add_eogre_hdr_cmd_seq = (((((base) as *mut u8).wrapping_offset((offset) as isize) as *mut core::ffi::c_void)) as *mut ipa_hw_hdr_proc_ctx_add_eogre_hdr_cmd_seq);
                            ipa_hw_hdr_proc_ctx_tlv::__bf_set_type((((&raw mut ((*(ctx)).hdr_add).tlv)) as *mut ipa_hw_hdr_proc_ctx_tlv), (((1 as i32)) as u32));
                            ipa_hw_hdr_proc_ctx_tlv::__bf_set_length((((&raw mut ((*(ctx)).hdr_add).tlv)) as *mut ipa_hw_hdr_proc_ctx_tlv), (((2 as i32)) as u32));
                            ipa_hw_hdr_proc_ctx_tlv::__bf_set_value((((&raw mut ((*(ctx)).hdr_add).tlv)) as *mut ipa_hw_hdr_proc_ctx_tlv), hdr_len);
                            hdr_addr = ((hdr_base_addr).wrapping_add((((*(offset_entry)).offset) as u64)));
                            {
                                (0 as i32);
                                {
                                    if !(ipa3_get_ipc_logbuf()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d header address 0x%llx\n\0".as_ptr()) as *const u8), ((b"ipahal_cp_proc_ctx_to_hw_buff_v3\0".as_ptr()) as *const u8), (2241 as i32), hdr_addr);
                                    }
                                }
                                {
                                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d header address 0x%llx\n\0".as_ptr()) as *const u8), ((b"ipahal_cp_proc_ctx_to_hw_buff_v3\0".as_ptr()) as *const u8), (2241 as i32), hdr_addr);
                                    }
                                }
                            }
                            {
                                ((*(ctx)).hdr_add).hdr_addr = ((((hdr_addr) & ((((4294967295 as u32)) as u64)))) as u32);
                                ((*(ctx)).hdr_add).hdr_addr_hi = ((((((hdr_addr) >> (((16 as i32)) as u32))) >> (((16 as i32)) as u32))) as u32);
                            }
                            if (!(is_64)) {
                                ((*(ctx)).hdr_add).hdr_addr_hi = (0 as u32);
                            }
                            ipa_hw_hdr_proc_ctx_tlv::__bf_set_type((((&raw mut ((*(ctx)).eogre_params).tlv)) as *mut ipa_hw_hdr_proc_ctx_tlv), (((3 as i32)) as u32));
                            ipa_hw_hdr_proc_ctx_tlv::__bf_set_length((((&raw mut ((*(ctx)).eogre_params).tlv)) as *mut ipa_hw_hdr_proc_ctx_tlv), (((1 as i32)) as u32));
                            ipa_hw_hdr_proc_ctx_tlv::__bf_set_value((((&raw mut ((*(ctx)).eogre_params).tlv)) as *mut ipa_hw_hdr_proc_ctx_tlv), (((17 as i32)) as u32));
                            ipa_eogre_header_add_procparams::__bf_set_eth_hdr_retained((((&raw mut ((*(ctx)).eogre_params).eogre_params)) as *mut ipa_eogre_header_add_procparams), ipa_eogre_header_add_procparams::__bf_get_eth_hdr_retained((((&raw mut (*(eogre_params)).hdr_add_param)) as *const ipa_eogre_header_add_procparams)));
                            ipa_eogre_header_add_procparams::__bf_set_input_ip_version((((&raw mut ((*(ctx)).eogre_params).eogre_params)) as *mut ipa_eogre_header_add_procparams), ipa_eogre_header_add_procparams::__bf_get_input_ip_version((((&raw mut (*(eogre_params)).hdr_add_param)) as *const ipa_eogre_header_add_procparams)));
                            ipa_eogre_header_add_procparams::__bf_set_output_ip_version((((&raw mut ((*(ctx)).eogre_params).eogre_params)) as *mut ipa_eogre_header_add_procparams), ipa_eogre_header_add_procparams::__bf_get_output_ip_version((((&raw mut (*(eogre_params)).hdr_add_param)) as *const ipa_eogre_header_add_procparams)));
                            ipa_eogre_header_add_procparams::__bf_set_second_pass((((&raw mut ((*(ctx)).eogre_params).eogre_params)) as *mut ipa_eogre_header_add_procparams), ipa_eogre_header_add_procparams::__bf_get_second_pass((((&raw mut (*(eogre_params)).hdr_add_param)) as *const ipa_eogre_header_add_procparams)));
                            {
                                (0 as i32);
                                {
                                    if !(ipa3_get_ipc_logbuf()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d command id %d\n\0".as_ptr()) as *const u8), ((b"ipahal_cp_proc_ctx_to_hw_buff_v3\0".as_ptr()) as *const u8), (2257 as i32), ((ipa_hw_hdr_proc_ctx_tlv::__bf_get_value((((&raw mut ((*(ctx)).eogre_params).tlv)) as *const ipa_hw_hdr_proc_ctx_tlv))) as i32));
                                    }
                                }
                                {
                                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d command id %d\n\0".as_ptr()) as *const u8), ((b"ipahal_cp_proc_ctx_to_hw_buff_v3\0".as_ptr()) as *const u8), (2257 as i32), ((ipa_hw_hdr_proc_ctx_tlv::__bf_get_value((((&raw mut ((*(ctx)).eogre_params).tlv)) as *const ipa_hw_hdr_proc_ctx_tlv))) as i32));
                                    }
                                }
                            }
                            {
                                (0 as i32);
                                {
                                    if !(ipa3_get_ipc_logbuf()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d eth_hdr_retained %d input_ip_version %d output_ip_version %d second_pass %d\n\0".as_ptr()) as *const u8), ((b"ipahal_cp_proc_ctx_to_hw_buff_v3\0".as_ptr()) as *const u8), (2262 as i32), ((ipa_eogre_header_add_procparams::__bf_get_eth_hdr_retained((((&raw mut (*(eogre_params)).hdr_add_param)) as *const ipa_eogre_header_add_procparams))) as i32), ((ipa_eogre_header_add_procparams::__bf_get_input_ip_version((((&raw mut (*(eogre_params)).hdr_add_param)) as *const ipa_eogre_header_add_procparams))) as i32), ((ipa_eogre_header_add_procparams::__bf_get_output_ip_version((((&raw mut (*(eogre_params)).hdr_add_param)) as *const ipa_eogre_header_add_procparams))) as i32), ((ipa_eogre_header_add_procparams::__bf_get_second_pass((((&raw mut (*(eogre_params)).hdr_add_param)) as *const ipa_eogre_header_add_procparams))) as i32));
                                    }
                                }
                                {
                                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d eth_hdr_retained %d input_ip_version %d output_ip_version %d second_pass %d\n\0".as_ptr()) as *const u8), ((b"ipahal_cp_proc_ctx_to_hw_buff_v3\0".as_ptr()) as *const u8), (2262 as i32), ((ipa_eogre_header_add_procparams::__bf_get_eth_hdr_retained((((&raw mut (*(eogre_params)).hdr_add_param)) as *const ipa_eogre_header_add_procparams))) as i32), ((ipa_eogre_header_add_procparams::__bf_get_input_ip_version((((&raw mut (*(eogre_params)).hdr_add_param)) as *const ipa_eogre_header_add_procparams))) as i32), ((ipa_eogre_header_add_procparams::__bf_get_output_ip_version((((&raw mut (*(eogre_params)).hdr_add_param)) as *const ipa_eogre_header_add_procparams))) as i32), ((ipa_eogre_header_add_procparams::__bf_get_second_pass((((&raw mut (*(eogre_params)).hdr_add_param)) as *const ipa_eogre_header_add_procparams))) as i32));
                                    }
                                }
                            }
                            ipa_hw_hdr_proc_ctx_tlv::__bf_set_type((((&raw mut (*(ctx)).end)) as *mut ipa_hw_hdr_proc_ctx_tlv), (0 as u32));
                            ipa_hw_hdr_proc_ctx_tlv::__bf_set_length((((&raw mut (*(ctx)).end)) as *mut ipa_hw_hdr_proc_ctx_tlv), (0 as u32));
                            ipa_hw_hdr_proc_ctx_tlv::__bf_set_value((((&raw mut (*(ctx)).end)) as *mut ipa_hw_hdr_proc_ctx_tlv), (0 as u32));
                        } else {
                            if ((r#type) == ((((12 as i32)) as u32))) {
                                let mut ctx: *mut ipa_hw_hdr_proc_ctx_remove_eogre_hdr_cmd_seq = (((((base) as *mut u8).wrapping_offset((offset) as isize) as *mut core::ffi::c_void)) as *mut ipa_hw_hdr_proc_ctx_remove_eogre_hdr_cmd_seq);
                                ipa_hw_hdr_proc_ctx_tlv::__bf_set_type((((&raw mut ((*(ctx)).hdr_add).tlv)) as *mut ipa_hw_hdr_proc_ctx_tlv), (((1 as i32)) as u32));
                                ipa_hw_hdr_proc_ctx_tlv::__bf_set_length((((&raw mut ((*(ctx)).hdr_add).tlv)) as *mut ipa_hw_hdr_proc_ctx_tlv), (((2 as i32)) as u32));
                                ipa_hw_hdr_proc_ctx_tlv::__bf_set_value((((&raw mut ((*(ctx)).hdr_add).tlv)) as *mut ipa_hw_hdr_proc_ctx_tlv), hdr_len);
                                hdr_addr = ((hdr_base_addr).wrapping_add((((*(offset_entry)).offset) as u64)));
                                {
                                    (0 as i32);
                                    {
                                        if !(ipa3_get_ipc_logbuf()).is_null() {
                                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d header address 0x%llx length %d\n\0".as_ptr()) as *const u8), ((b"ipahal_cp_proc_ctx_to_hw_buff_v3\0".as_ptr()) as *const u8), (2276 as i32), hdr_addr, ((ipa_hw_hdr_proc_ctx_tlv::__bf_get_value((((&raw mut ((*(ctx)).hdr_add).tlv)) as *const ipa_hw_hdr_proc_ctx_tlv))) as i32));
                                        }
                                    }
                                    {
                                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d header address 0x%llx length %d\n\0".as_ptr()) as *const u8), ((b"ipahal_cp_proc_ctx_to_hw_buff_v3\0".as_ptr()) as *const u8), (2276 as i32), hdr_addr, ((ipa_hw_hdr_proc_ctx_tlv::__bf_get_value((((&raw mut ((*(ctx)).hdr_add).tlv)) as *const ipa_hw_hdr_proc_ctx_tlv))) as i32));
                                        }
                                    }
                                }
                                {
                                    ((*(ctx)).hdr_add).hdr_addr = ((((hdr_addr) & ((((4294967295 as u32)) as u64)))) as u32);
                                    ((*(ctx)).hdr_add).hdr_addr_hi = ((((((hdr_addr) >> (((16 as i32)) as u32))) >> (((16 as i32)) as u32))) as u32);
                                }
                                if (!(is_64)) {
                                    ((*(ctx)).hdr_add).hdr_addr_hi = (0 as u32);
                                }
                                ipa_hw_hdr_proc_ctx_tlv::__bf_set_type((((&raw mut ((*(ctx)).eogre_params).tlv)) as *mut ipa_hw_hdr_proc_ctx_tlv), (((3 as i32)) as u32));
                                ipa_hw_hdr_proc_ctx_tlv::__bf_set_length((((&raw mut ((*(ctx)).eogre_params).tlv)) as *mut ipa_hw_hdr_proc_ctx_tlv), (((1 as i32)) as u32));
                                ipa_hw_hdr_proc_ctx_tlv::__bf_set_value((((&raw mut ((*(ctx)).eogre_params).tlv)) as *mut ipa_hw_hdr_proc_ctx_tlv), (((18 as i32)) as u32));
                                ipa_eogre_header_remove_procparams::__bf_set_hdr_len_remove((((&raw mut ((*(ctx)).eogre_params).eogre_params)) as *mut ipa_eogre_header_remove_procparams), ipa_eogre_header_remove_procparams::__bf_get_hdr_len_remove((((&raw mut (*(eogre_params)).hdr_remove_param)) as *const ipa_eogre_header_remove_procparams)));
                                ipa_hw_hdr_proc_ctx_tlv::__bf_set_type((((&raw mut (*(ctx)).end)) as *mut ipa_hw_hdr_proc_ctx_tlv), (0 as u32));
                                ipa_hw_hdr_proc_ctx_tlv::__bf_set_length((((&raw mut (*(ctx)).end)) as *mut ipa_hw_hdr_proc_ctx_tlv), (0 as u32));
                                ipa_hw_hdr_proc_ctx_tlv::__bf_set_value((((&raw mut (*(ctx)).end)) as *mut ipa_hw_hdr_proc_ctx_tlv), (0 as u32));
                            } else {
                                let mut ctx: *mut ipa_hw_hdr_proc_ctx_add_hdr_cmd_seq = (((((base) as *mut u8).wrapping_offset((offset) as isize) as *mut core::ffi::c_void)) as *mut ipa_hw_hdr_proc_ctx_add_hdr_cmd_seq);
                                ipa_hw_hdr_proc_ctx_tlv::__bf_set_type((((&raw mut ((*(ctx)).hdr_add).tlv)) as *mut ipa_hw_hdr_proc_ctx_tlv), (((1 as i32)) as u32));
                                ipa_hw_hdr_proc_ctx_tlv::__bf_set_length((((&raw mut ((*(ctx)).hdr_add).tlv)) as *mut ipa_hw_hdr_proc_ctx_tlv), (((2 as i32)) as u32));
                                ipa_hw_hdr_proc_ctx_tlv::__bf_set_value((((&raw mut ((*(ctx)).hdr_add).tlv)) as *mut ipa_hw_hdr_proc_ctx_tlv), hdr_len);
                                hdr_addr = ((hdr_base_addr).wrapping_add((((*(offset_entry)).offset) as u64)));
                                {
                                    (0 as i32);
                                    {
                                        if !(ipa3_get_ipc_logbuf()).is_null() {
                                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d header address 0x%llx\n\0".as_ptr()) as *const u8), ((b"ipahal_cp_proc_ctx_to_hw_buff_v3\0".as_ptr()) as *const u8), (2300 as i32), hdr_addr);
                                        }
                                    }
                                    {
                                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d header address 0x%llx\n\0".as_ptr()) as *const u8), ((b"ipahal_cp_proc_ctx_to_hw_buff_v3\0".as_ptr()) as *const u8), (2300 as i32), hdr_addr);
                                        }
                                    }
                                }
                                {
                                    ((*(ctx)).hdr_add).hdr_addr = ((((hdr_addr) & ((((4294967295 as u32)) as u64)))) as u32);
                                    ((*(ctx)).hdr_add).hdr_addr_hi = ((((((hdr_addr) >> (((16 as i32)) as u32))) >> (((16 as i32)) as u32))) as u32);
                                }
                                if (!(is_64)) {
                                    ((*(ctx)).hdr_add).hdr_addr_hi = (0 as u32);
                                }
                                ipa_hw_hdr_proc_ctx_tlv::__bf_set_type((((&raw mut (*(ctx)).cmd)) as *mut ipa_hw_hdr_proc_ctx_tlv), (((3 as i32)) as u32));
                                ipa_hw_hdr_proc_ctx_tlv::__bf_set_length((((&raw mut (*(ctx)).cmd)) as *mut ipa_hw_hdr_proc_ctx_tlv), (0 as u32));
                                match ((r#type) as i128) {
                                    1 => '__kf_sw_1: {
                                        ipa_hw_hdr_proc_ctx_tlv::__bf_set_value((((&raw mut (*(ctx)).cmd)) as *mut ipa_hw_hdr_proc_ctx_tlv), (((9 as i32)) as u32));
                                        break '__kf_sw_1;
                                    },
                                    2 => '__kf_sw_1: {
                                        ipa_hw_hdr_proc_ctx_tlv::__bf_set_value((((&raw mut (*(ctx)).cmd)) as *mut ipa_hw_hdr_proc_ctx_tlv), (((8 as i32)) as u32));
                                        break '__kf_sw_1;
                                    },
                                    3 => '__kf_sw_1: {
                                        ipa_hw_hdr_proc_ctx_tlv::__bf_set_value((((&raw mut (*(ctx)).cmd)) as *mut ipa_hw_hdr_proc_ctx_tlv), (((7 as i32)) as u32));
                                        break '__kf_sw_1;
                                    },
                                    4 => '__kf_sw_1: {
                                        ipa_hw_hdr_proc_ctx_tlv::__bf_set_value((((&raw mut (*(ctx)).cmd)) as *mut ipa_hw_hdr_proc_ctx_tlv), (((6 as i32)) as u32));
                                        break '__kf_sw_1;
                                    },
                                    10 => '__kf_sw_1: {
                                        ipa_hw_hdr_proc_ctx_tlv::__bf_set_value((((&raw mut (*(ctx)).cmd)) as *mut ipa_hw_hdr_proc_ctx_tlv), (((16 as i32)) as u32));
                                        break '__kf_sw_1;
                                    },
                                    _ => '__kf_sw_1: {
                                        {
                                            { {
}
_printk(((b"\x013ipahal %s:%d unknown ipa_hdr_proc_type %d\0".as_ptr()) as *const u8), ((b"ipahal_cp_proc_ctx_to_hw_buff_v3\0".as_ptr()) as *const u8), (2324 as i32), r#type) };
                                            {
                                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d unknown ipa_hdr_proc_type %d\0".as_ptr()) as *const u8), ((b"ipahal_cp_proc_ctx_to_hw_buff_v3\0".as_ptr()) as *const u8), (2324 as i32), r#type);
                                                }
                                            }
                                            {
                                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d unknown ipa_hdr_proc_type %d\0".as_ptr()) as *const u8), ((b"ipahal_cp_proc_ctx_to_hw_buff_v3\0".as_ptr()) as *const u8), (2324 as i32), r#type);
                                                }
                                            }
                                        }
                                        { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipahal_135();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
                                        return ((22 as i32)).wrapping_neg();
                                    },
                                }
                                {
                                    (0 as i32);
                                    {
                                        if !(ipa3_get_ipc_logbuf()).is_null() {
                                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d command id %d\n\0".as_ptr()) as *const u8), ((b"ipahal_cp_proc_ctx_to_hw_buff_v3\0".as_ptr()) as *const u8), (2328 as i32), ((ipa_hw_hdr_proc_ctx_tlv::__bf_get_value((((&raw mut (*(ctx)).cmd)) as *const ipa_hw_hdr_proc_ctx_tlv))) as i32));
                                        }
                                    }
                                    {
                                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d command id %d\n\0".as_ptr()) as *const u8), ((b"ipahal_cp_proc_ctx_to_hw_buff_v3\0".as_ptr()) as *const u8), (2328 as i32), ((ipa_hw_hdr_proc_ctx_tlv::__bf_get_value((((&raw mut (*(ctx)).cmd)) as *const ipa_hw_hdr_proc_ctx_tlv))) as i32));
                                        }
                                    }
                                }
                                ipa_hw_hdr_proc_ctx_tlv::__bf_set_type((((&raw mut (*(ctx)).end)) as *mut ipa_hw_hdr_proc_ctx_tlv), (0 as u32));
                                ipa_hw_hdr_proc_ctx_tlv::__bf_set_length((((&raw mut (*(ctx)).end)) as *mut ipa_hw_hdr_proc_ctx_tlv), (0 as u32));
                                ipa_hw_hdr_proc_ctx_tlv::__bf_set_value((((&raw mut (*(ctx)).end)) as *mut ipa_hw_hdr_proc_ctx_tlv), (0 as u32));
                            }
                        }
                    }
                }
            }
        }
    }
    return (0 as i32);
}

// source line 2344
unsafe extern "C" fn ipahal_get_proc_ctx_needed_len_v3(mut r#type: u32) -> i32 {
    let mut ret: i32 = 0 as i32;
    match ((r#type) as i128) {
        0 => '__kf_sw_1: {
            ret = (((16u64)) as i32);
            break '__kf_sw_1;
        },
        1 | 2 | 3 | 4 => '__kf_sw_1: {
            ret = (((20u64)) as i32);
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            ret = (((28u64)) as i32);
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            ret = (((24u64)) as i32);
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            ret = (((28u64)) as i32);
            break '__kf_sw_1;
        },
        9 => '__kf_sw_1: {
            ret = (((24u64)) as i32);
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            ret = (((24u64)) as i32);
            break '__kf_sw_1;
        },
        11 => '__kf_sw_1: {
            ret = (((24u64)) as i32);
            break '__kf_sw_1;
        },
        12 => '__kf_sw_1: {
            ret = (((24u64)) as i32);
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
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipahal_get_proc_ctx_needed_len_v3\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipahal %s:%d invalid ipa_hdr_proc_type %d\n\0".as_ptr()) as *const u8), ((b"ipahal_get_proc_ctx_needed_len_v3\0".as_ptr()) as *const u8), (2384 as i32), r#type) };
}
 };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d invalid ipa_hdr_proc_type %d\n\0".as_ptr()) as *const u8), ((b"ipahal_get_proc_ctx_needed_len_v3\0".as_ptr()) as *const u8), (2384 as i32), r#type);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d invalid ipa_hdr_proc_type %d\n\0".as_ptr()) as *const u8), ((b"ipahal_get_proc_ctx_needed_len_v3\0".as_ptr()) as *const u8), (2384 as i32), r#type);
                    }
                }
            }
            ret = ((1 as i32)).wrapping_neg();
        },
    }
    return ret;
}

// source line 2415
unsafe extern "C" fn ipahal_hdr_init(mut ipa_hw_type: u32) {
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Entry - HW_TYPE=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_hdr_init\0".as_ptr()) as *const u8), (2418 as i32), ipa_hw_type);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Entry - HW_TYPE=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_hdr_init\0".as_ptr()) as *const u8), (2418 as i32), ipa_hw_type);
            }
        }
    }
    match ((ipa_hw_type) as i128) {
        _ => '__kf_sw_1: {
            (hdr_funcs).ipahal_cp_hdr_to_hw_buff = Some(ipahal_cp_hdr_to_hw_buff_v3);
            (hdr_funcs).ipahal_cp_proc_ctx_to_hw_buff = Some(ipahal_cp_proc_ctx_to_hw_buff_v3);
            (hdr_funcs).ipahal_get_proc_ctx_needed_len = Some(ipahal_get_proc_ctx_needed_len_v3);
        },
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Exit\n\0".as_ptr()) as *const u8), ((b"ipahal_hdr_init\0".as_ptr()) as *const u8), (2435 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Exit\n\0".as_ptr()) as *const u8), ((b"ipahal_hdr_init\0".as_ptr()) as *const u8), (2435 as i32));
            }
        }
    }
}

// source line 2446
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipahal_cp_hdr_to_hw_buff(mut base: *mut core::ffi::c_void, mut offset: u32, mut hdr: *mut u8, mut hdr_len: u32) {
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Entry\n\0".as_ptr()) as *const u8), ((b"ipahal_cp_hdr_to_hw_buff\0".as_ptr()) as *const u8), (2449 as i32));
            }
        }
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d base %pK, offset %d, hdr %pK, hdr_len %d\n\0".as_ptr()) as *const u8), ((b"ipahal_cp_hdr_to_hw_buff\0".as_ptr()) as *const u8), (2451 as i32), base, offset, hdr, hdr_len);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d base %pK, offset %d, hdr %pK, hdr_len %d\n\0".as_ptr()) as *const u8), ((b"ipahal_cp_hdr_to_hw_buff\0".as_ptr()) as *const u8), (2451 as i32), base, offset, hdr, hdr_len);
            }
        }
    }
    if (((!(!(base).is_null()))) || ((!(!(hdr).is_null())))) {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d failed on validating params\n\0".as_ptr()) as *const u8), ((b"ipahal_cp_hdr_to_hw_buff\0".as_ptr()) as *const u8), (2453 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d failed on validating params\n\0".as_ptr()) as *const u8), ((b"ipahal_cp_hdr_to_hw_buff\0".as_ptr()) as *const u8), (2453 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d failed on validating params\n\0".as_ptr()) as *const u8), ((b"ipahal_cp_hdr_to_hw_buff\0".as_ptr()) as *const u8), (2453 as i32));
                }
            }
        }
        return;
    }
    (((hdr_funcs).ipahal_cp_hdr_to_hw_buff).unwrap_unchecked())(base, offset, hdr, hdr_len);
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Exit\n\0".as_ptr()) as *const u8), ((b"ipahal_cp_hdr_to_hw_buff\0".as_ptr()) as *const u8), (2459 as i32));
            }
        }
    }
}

// source line 2476
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipahal_cp_proc_ctx_to_hw_buff(mut r#type: u32, mut base: *mut core::ffi::c_void, mut offset: u32, mut hdr_len: u32, mut hdr_base_addr: u64, mut offset_entry: *mut ipa_hdr_offset_entry, mut l2tp_params: *mut ipa_l2tp_hdr_proc_ctx_params, mut eogre_params: *mut ipa_eogre_hdr_proc_ctx_params, mut generic_params: *mut ipa_eth_II_to_eth_II_ex_procparams, mut is_64: bool) -> i32 {
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d type %d, base %pK, offset %d, hdr_len %d, hdr_base_addr %llu, offset_entry %pK, bool %d\n\0".as_ptr()) as *const u8), ((b"ipahal_cp_proc_ctx_to_hw_buff\0".as_ptr()) as *const u8), (2486 as i32), r#type, base, offset, hdr_len, hdr_base_addr, offset_entry, ((is_64) as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d type %d, base %pK, offset %d, hdr_len %d, hdr_base_addr %llu, offset_entry %pK, bool %d\n\0".as_ptr()) as *const u8), ((b"ipahal_cp_proc_ctx_to_hw_buff\0".as_ptr()) as *const u8), (2486 as i32), r#type, base, offset, hdr_len, hdr_base_addr, offset_entry, ((is_64) as i32));
            }
        }
    }
    if (((((!(!(base).is_null()))) || ((!(!(offset_entry).is_null()))))) || ((!((hdr_base_addr) != 0)))) {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d invalid input: hdr_len:%u hdr_base_addr:%llu offset_entry:%pK\n\0".as_ptr()) as *const u8), ((b"ipahal_cp_proc_ctx_to_hw_buff\0".as_ptr()) as *const u8), (2491 as i32), hdr_len, hdr_base_addr, offset_entry) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d invalid input: hdr_len:%u hdr_base_addr:%llu offset_entry:%pK\n\0".as_ptr()) as *const u8), ((b"ipahal_cp_proc_ctx_to_hw_buff\0".as_ptr()) as *const u8), (2491 as i32), hdr_len, hdr_base_addr, offset_entry);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d invalid input: hdr_len:%u hdr_base_addr:%llu offset_entry:%pK\n\0".as_ptr()) as *const u8), ((b"ipahal_cp_proc_ctx_to_hw_buff\0".as_ptr()) as *const u8), (2491 as i32), hdr_len, hdr_base_addr, offset_entry);
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    return (((hdr_funcs).ipahal_cp_proc_ctx_to_hw_buff).unwrap_unchecked())(r#type, base, offset, hdr_len, hdr_base_addr, offset_entry, l2tp_params, eogre_params, generic_params, is_64);
}

// source line 2507
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipahal_get_proc_ctx_needed_len(mut r#type: u32) -> i32 {
    let mut res: i32 = 0 as i32;
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d entry\n\0".as_ptr()) as *const u8), ((b"ipahal_get_proc_ctx_needed_len\0".as_ptr()) as *const u8), (2511 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d entry\n\0".as_ptr()) as *const u8), ((b"ipahal_get_proc_ctx_needed_len\0".as_ptr()) as *const u8), (2511 as i32));
            }
        }
    }
    res = (((hdr_funcs).ipahal_get_proc_ctx_needed_len).unwrap_unchecked())(r#type);
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Exit\n\0".as_ptr()) as *const u8), ((b"ipahal_get_proc_ctx_needed_len\0".as_ptr()) as *const u8), (2515 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Exit\n\0".as_ptr()) as *const u8), ((b"ipahal_get_proc_ctx_needed_len\0".as_ptr()) as *const u8), (2515 as i32));
            }
        }
    }
    return res;
}

// source line 2520
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipahal_init(mut ipa_hw_type: u32, mut base: *mut core::ffi::c_void, mut ipa_cfg_offset: u32, mut ipa_pdev: *mut device) -> i32 {
    let mut result: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_bail_err_exit: {
        '__lbl_bail_free_ctx: {
            '__lbl_bail_free_fltrt: {
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Entry - IPA HW TYPE=%d base=%pK ipa_pdev=%pK\n\0".as_ptr()) as *const u8), ((b"ipahal_init\0".as_ptr()) as *const u8), (2526 as i32), ipa_hw_type, base, ipa_pdev);
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Entry - IPA HW TYPE=%d base=%pK ipa_pdev=%pK\n\0".as_ptr()) as *const u8), ((b"ipahal_init\0".as_ptr()) as *const u8), (2526 as i32), ipa_hw_type, base, ipa_pdev);
                        }
                    }
                }
                ipahal_ctx = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((72u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((72u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipahal_context);
                if (!(!(ipahal_ctx).is_null())) {
                    {
                        { {
}
_printk(((b"\x013ipahal %s:%d kzalloc err for ipahal_ctx\n\0".as_ptr()) as *const u8), ((b"ipahal_init\0".as_ptr()) as *const u8), (2530 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d kzalloc err for ipahal_ctx\n\0".as_ptr()) as *const u8), ((b"ipahal_init\0".as_ptr()) as *const u8), (2530 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d kzalloc err for ipahal_ctx\n\0".as_ptr()) as *const u8), ((b"ipahal_init\0".as_ptr()) as *const u8), (2530 as i32));
                            }
                        }
                    }
                    result = ((12 as i32)).wrapping_neg();
                    break '__lbl_bail_err_exit;
                }
                if ((ipa_hw_type) < ((((10 as i32)) as u32))) {
                    {
                        { {
}
_printk(((b"\x013ipahal %s:%d ipahal supported on IPAv3 and later only\n\0".as_ptr()) as *const u8), ((b"ipahal_init\0".as_ptr()) as *const u8), (2536 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d ipahal supported on IPAv3 and later only\n\0".as_ptr()) as *const u8), ((b"ipahal_init\0".as_ptr()) as *const u8), (2536 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d ipahal supported on IPAv3 and later only\n\0".as_ptr()) as *const u8), ((b"ipahal_init\0".as_ptr()) as *const u8), (2536 as i32));
                            }
                        }
                    }
                    result = ((22 as i32)).wrapping_neg();
                    break '__lbl_bail_free_ctx;
                }
                if ((ipa_hw_type) >= ((((26 as i32)) as u32))) {
                    {
                        { {
}
_printk(((b"\x013ipahal %s:%d invalid IPA HW type (%d)\n\0".as_ptr()) as *const u8), ((b"ipahal_init\0".as_ptr()) as *const u8), (2542 as i32), ipa_hw_type) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d invalid IPA HW type (%d)\n\0".as_ptr()) as *const u8), ((b"ipahal_init\0".as_ptr()) as *const u8), (2542 as i32), ipa_hw_type);
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d invalid IPA HW type (%d)\n\0".as_ptr()) as *const u8), ((b"ipahal_init\0".as_ptr()) as *const u8), (2542 as i32), ipa_hw_type);
                            }
                        }
                    }
                    result = ((22 as i32)).wrapping_neg();
                    break '__lbl_bail_free_ctx;
                }
                if (!(!(base).is_null())) {
                    {
                        { {
}
_printk(((b"\x013ipahal %s:%d invalid memory io mapping addr\n\0".as_ptr()) as *const u8), ((b"ipahal_init\0".as_ptr()) as *const u8), (2548 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d invalid memory io mapping addr\n\0".as_ptr()) as *const u8), ((b"ipahal_init\0".as_ptr()) as *const u8), (2548 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d invalid memory io mapping addr\n\0".as_ptr()) as *const u8), ((b"ipahal_init\0".as_ptr()) as *const u8), (2548 as i32));
                            }
                        }
                    }
                    result = ((22 as i32)).wrapping_neg();
                    break '__lbl_bail_free_ctx;
                }
                if (!(!(ipa_pdev).is_null())) {
                    {
                        { {
}
_printk(((b"\x013ipahal %s:%d invalid IPA platform device\n\0".as_ptr()) as *const u8), ((b"ipahal_init\0".as_ptr()) as *const u8), (2554 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d invalid IPA platform device\n\0".as_ptr()) as *const u8), ((b"ipahal_init\0".as_ptr()) as *const u8), (2554 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d invalid IPA platform device\n\0".as_ptr()) as *const u8), ((b"ipahal_init\0".as_ptr()) as *const u8), (2554 as i32));
                            }
                        }
                    }
                    result = ((22 as i32)).wrapping_neg();
                    break '__lbl_bail_free_ctx;
                }
                (*(ipahal_ctx)).hw_type = ipa_hw_type;
                (*(ipahal_ctx)).base = base;
                (*(ipahal_ctx)).ipa_cfg_offset = ipa_cfg_offset;
                (*(ipahal_ctx)).ipa_pdev = ipa_pdev;
                if (ipahal_reg_init(ipa_hw_type)) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipahal %s:%d failed to init ipahal reg\n\0".as_ptr()) as *const u8), ((b"ipahal_init\0".as_ptr()) as *const u8), (2565 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d failed to init ipahal reg\n\0".as_ptr()) as *const u8), ((b"ipahal_init\0".as_ptr()) as *const u8), (2565 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d failed to init ipahal reg\n\0".as_ptr()) as *const u8), ((b"ipahal_init\0".as_ptr()) as *const u8), (2565 as i32));
                            }
                        }
                    }
                    result = ((14 as i32)).wrapping_neg();
                    break '__lbl_bail_free_ctx;
                }
                if (ipahal_imm_cmd_init(ipa_hw_type)) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipahal %s:%d failed to init ipahal imm cmd\n\0".as_ptr()) as *const u8), ((b"ipahal_init\0".as_ptr()) as *const u8), (2571 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d failed to init ipahal imm cmd\n\0".as_ptr()) as *const u8), ((b"ipahal_init\0".as_ptr()) as *const u8), (2571 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d failed to init ipahal imm cmd\n\0".as_ptr()) as *const u8), ((b"ipahal_init\0".as_ptr()) as *const u8), (2571 as i32));
                            }
                        }
                    }
                    result = ((14 as i32)).wrapping_neg();
                    break '__lbl_bail_free_ctx;
                }
                if (ipahal_pkt_status_init(ipa_hw_type)) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipahal %s:%d failed to init ipahal pkt status\n\0".as_ptr()) as *const u8), ((b"ipahal_init\0".as_ptr()) as *const u8), (2577 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d failed to init ipahal pkt status\n\0".as_ptr()) as *const u8), ((b"ipahal_init\0".as_ptr()) as *const u8), (2577 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d failed to init ipahal pkt status\n\0".as_ptr()) as *const u8), ((b"ipahal_init\0".as_ptr()) as *const u8), (2577 as i32));
                            }
                        }
                    }
                    result = ((14 as i32)).wrapping_neg();
                    break '__lbl_bail_free_ctx;
                }
                if (ipahal_qmap_init(ipa_hw_type)) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipahal %s:%d failed to init ipahal qmap\n\0".as_ptr()) as *const u8), ((b"ipahal_init\0".as_ptr()) as *const u8), (2583 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d failed to init ipahal qmap\n\0".as_ptr()) as *const u8), ((b"ipahal_init\0".as_ptr()) as *const u8), (2583 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d failed to init ipahal qmap\n\0".as_ptr()) as *const u8), ((b"ipahal_init\0".as_ptr()) as *const u8), (2583 as i32));
                            }
                        }
                    }
                    result = ((14 as i32)).wrapping_neg();
                    break '__lbl_bail_free_ctx;
                }
                ipahal_hdr_init(ipa_hw_type);
                if (ipahal_fltrt_init(ipa_hw_type)) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipahal %s:%d failed to init ipahal flt rt\n\0".as_ptr()) as *const u8), ((b"ipahal_init\0".as_ptr()) as *const u8), (2591 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d failed to init ipahal flt rt\n\0".as_ptr()) as *const u8), ((b"ipahal_init\0".as_ptr()) as *const u8), (2591 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d failed to init ipahal flt rt\n\0".as_ptr()) as *const u8), ((b"ipahal_init\0".as_ptr()) as *const u8), (2591 as i32));
                            }
                        }
                    }
                    result = ((14 as i32)).wrapping_neg();
                    break '__lbl_bail_free_ctx;
                }
                if (ipahal_hw_stats_init(ipa_hw_type)) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipahal %s:%d failed to init ipahal hw stats\n\0".as_ptr()) as *const u8), ((b"ipahal_init\0".as_ptr()) as *const u8), (2597 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d failed to init ipahal hw stats\n\0".as_ptr()) as *const u8), ((b"ipahal_init\0".as_ptr()) as *const u8), (2597 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d failed to init ipahal hw stats\n\0".as_ptr()) as *const u8), ((b"ipahal_init\0".as_ptr()) as *const u8), (2597 as i32));
                            }
                        }
                    }
                    result = ((14 as i32)).wrapping_neg();
                    break '__lbl_bail_free_fltrt;
                }
                if (ipahal_nat_init(ipa_hw_type)) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipahal %s:%d failed to init ipahal NAT\n\0".as_ptr()) as *const u8), ((b"ipahal_init\0".as_ptr()) as *const u8), (2603 as i32)) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d failed to init ipahal NAT\n\0".as_ptr()) as *const u8), ((b"ipahal_init\0".as_ptr()) as *const u8), (2603 as i32));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d failed to init ipahal NAT\n\0".as_ptr()) as *const u8), ((b"ipahal_init\0".as_ptr()) as *const u8), (2603 as i32));
                            }
                        }
                    }
                    result = ((14 as i32)).wrapping_neg();
                    break '__lbl_bail_free_fltrt;
                }
                (*(ipahal_ctx)).regdumpbuf = ipc_log_context_create((50 as i32), ((b"ipa_regs\0".as_ptr()) as *const u8), (((65536 as i32)) as u32));
                if (((*(ipahal_ctx)).regdumpbuf) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) {
                    { {
}
_printk(((b"\x013ipahal %s:%d failed to create IPA regdump log, continue...\n\0".as_ptr()) as *const u8), ((b"ipahal_init\0".as_ptr()) as *const u8), (2612 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d failed to create IPA regdump log, continue...\n\0".as_ptr()) as *const u8), ((b"ipahal_init\0".as_ptr()) as *const u8), (2612 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d failed to create IPA regdump log, continue...\n\0".as_ptr()) as *const u8), ((b"ipahal_init\0".as_ptr()) as *const u8), (2612 as i32));
                        }
                    }
                }
                ipahal_debugfs_init();
                return (0 as i32);
            } // label: bail_free_fltrt
            ipahal_fltrt_destroy();
        } // label: bail_free_ctx
        if !((*(ipahal_ctx)).regdumpbuf).is_null() {
            ipc_log_context_destroy((*(ipahal_ctx)).regdumpbuf);
        }
        kfree(((ipahal_ctx) as *const core::ffi::c_void));
        ipahal_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_context);
    } // label: bail_err_exit
    return result;
    0 as i32
}

// source line 2629
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipahal_destroy() {
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Entry\n\0".as_ptr()) as *const u8), ((b"ipahal_destroy\0".as_ptr()) as *const u8), (2631 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Entry\n\0".as_ptr()) as *const u8), ((b"ipahal_destroy\0".as_ptr()) as *const u8), (2631 as i32));
            }
        }
    }
    ipahal_fltrt_destroy();
    ipahal_debugfs_remove();
    kfree(((ipahal_ctx) as *const core::ffi::c_void));
    ipahal_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_context);
}

// source line 2638
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipahal_free_dma_mem(mut mem: *mut ipa_mem_buffer) {
    if core::hint::likely(!(mem).is_null()) {
        dma_free_coherent((*(ipahal_ctx)).ipa_pdev, (((*(mem)).size) as u64), (*(mem)).base, (*(mem)).phys_base);
        (*(mem)).size = (0 as u32);
        (*(mem)).base = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        (*(mem)).phys_base = (0 as u64);
    }
}

// source line 2660
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_qmap_hdr_parse_v4_5(mut qmap_hdr: *mut qmap_hdr_u, mut qmap_data_rslt: *mut qmap_hdr_data) {
    (*(qmap_data_rslt)).cd = ((qmap_hdr_v5_0::__bf_get_cd((((&raw mut (*(qmap_hdr)).qmap5_0)) as *const qmap_hdr_v5_0))) as u8);
    (*(qmap_data_rslt)).qmap_next_hdr = ((qmap_hdr_v5_0::__bf_get_qmap_next_hdr((((&raw mut (*(qmap_hdr)).qmap5_0)) as *const qmap_hdr_v5_0))) as u8);
    (*(qmap_data_rslt)).pad = ((qmap_hdr_v5_0::__bf_get_pad((((&raw mut (*(qmap_hdr)).qmap5_0)) as *const qmap_hdr_v5_0))) as u8);
    (*(qmap_data_rslt)).mux_id = ((qmap_hdr_v5_0::__bf_get_mux_id((((&raw mut (*(qmap_hdr)).qmap5_0)) as *const qmap_hdr_v5_0))) as u8);
    (*(qmap_data_rslt)).packet_len_with_pad = ((qmap_hdr_v5_0::__bf_get_packet_len_with_pad((((&raw mut (*(qmap_hdr)).qmap5_0)) as *const qmap_hdr_v5_0))) as u16);
    (*(qmap_data_rslt)).hdr_type = ((qmap_hdr_v5_0::__bf_get_hdr_type((((&raw mut (*(qmap_hdr)).qmap5_0)) as *const qmap_hdr_v5_0))) as u8);
    (*(qmap_data_rslt)).coal_next_hdr = ((qmap_hdr_v5_0::__bf_get_coal_next_hdr((((&raw mut (*(qmap_hdr)).qmap5_0)) as *const qmap_hdr_v5_0))) as u8);
    (*(qmap_data_rslt)).zero_checksum = ((qmap_hdr_v5_0::__bf_get_zero_checksum((((&raw mut (*(qmap_hdr)).qmap5_0)) as *const qmap_hdr_v5_0))) as u8);
}

// source line 2675
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_qmap_hdr_parse_v5_0(mut qmap_hdr: *mut qmap_hdr_u, mut qmap_data_rslt: *mut qmap_hdr_data) {
    (*(qmap_data_rslt)).cd = ((qmap_hdr_v5_0::__bf_get_cd((((&raw mut (*(qmap_hdr)).qmap5_0)) as *const qmap_hdr_v5_0))) as u8);
    (*(qmap_data_rslt)).qmap_next_hdr = ((qmap_hdr_v5_0::__bf_get_qmap_next_hdr((((&raw mut (*(qmap_hdr)).qmap5_0)) as *const qmap_hdr_v5_0))) as u8);
    (*(qmap_data_rslt)).pad = ((qmap_hdr_v5_0::__bf_get_pad((((&raw mut (*(qmap_hdr)).qmap5_0)) as *const qmap_hdr_v5_0))) as u8);
    (*(qmap_data_rslt)).mux_id = ((qmap_hdr_v5_0::__bf_get_mux_id((((&raw mut (*(qmap_hdr)).qmap5_0)) as *const qmap_hdr_v5_0))) as u8);
    (*(qmap_data_rslt)).packet_len_with_pad = ((qmap_hdr_v5_0::__bf_get_packet_len_with_pad((((&raw mut (*(qmap_hdr)).qmap5_0)) as *const qmap_hdr_v5_0))) as u16);
    (*(qmap_data_rslt)).hdr_type = ((qmap_hdr_v5_0::__bf_get_hdr_type((((&raw mut (*(qmap_hdr)).qmap5_0)) as *const qmap_hdr_v5_0))) as u8);
    (*(qmap_data_rslt)).coal_next_hdr = ((qmap_hdr_v5_0::__bf_get_coal_next_hdr((((&raw mut (*(qmap_hdr)).qmap5_0)) as *const qmap_hdr_v5_0))) as u8);
    (*(qmap_data_rslt)).ip_id_cfg = ((qmap_hdr_v5_0::__bf_get_ip_id_cfg((((&raw mut (*(qmap_hdr)).qmap5_0)) as *const qmap_hdr_v5_0))) as u8);
    (*(qmap_data_rslt)).zero_checksum = ((qmap_hdr_v5_0::__bf_get_zero_checksum((((&raw mut (*(qmap_hdr)).qmap5_0)) as *const qmap_hdr_v5_0))) as u8);
    (*(qmap_data_rslt)).additional_hdr_size = ((qmap_hdr_v5_0::__bf_get_additional_hdr_size((((&raw mut (*(qmap_hdr)).qmap5_0)) as *const qmap_hdr_v5_0))) as u8);
    (*(qmap_data_rslt)).segment_size = ((qmap_hdr_v5_0::__bf_get_segment_size((((&raw mut (*(qmap_hdr)).qmap5_0)) as *const qmap_hdr_v5_0))) as u16);
}

// source line 2693
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_qmap_hdr_parse_v5_5(mut qmap_hdr: *mut qmap_hdr_u, mut qmap_data_rslt: *mut qmap_hdr_data) {
    (*(qmap_data_rslt)).cd = qmap_hdr_v5_5::__bf_get_cd((((&raw mut (*(qmap_hdr)).qmap5_5)) as *const qmap_hdr_v5_5));
    (*(qmap_data_rslt)).qmap_next_hdr = qmap_hdr_v5_5::__bf_get_qmap_next_hdr((((&raw mut (*(qmap_hdr)).qmap5_5)) as *const qmap_hdr_v5_5));
    (*(qmap_data_rslt)).pad = qmap_hdr_v5_5::__bf_get_pad((((&raw mut (*(qmap_hdr)).qmap5_5)) as *const qmap_hdr_v5_5));
    (*(qmap_data_rslt)).mux_id = core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(qmap_hdr)).qmap5_5)) as *mut qmap_hdr_v5_5)).mux_id)) as *const u8);
    (*(qmap_data_rslt)).packet_len_with_pad = ((((__fswab16(core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(qmap_hdr)).qmap5_5)) as *mut qmap_hdr_v5_5)).packet_len_with_pad)) as *const u16))) as i32)) as u16);
    (*(qmap_data_rslt)).hdr_type = qmap_hdr_v5_5::__bf_get_hdr_type((((&raw mut (*(qmap_hdr)).qmap5_5)) as *const qmap_hdr_v5_5));
    (*(qmap_data_rslt)).coal_next_hdr = qmap_hdr_v5_5::__bf_get_coal_next_hdr((((&raw mut (*(qmap_hdr)).qmap5_5)) as *const qmap_hdr_v5_5));
    (*(qmap_data_rslt)).chksum_valid = qmap_hdr_v5_5::__bf_get_chksum_valid((((&raw mut (*(qmap_hdr)).qmap5_5)) as *const qmap_hdr_v5_5));
    (*(qmap_data_rslt)).num_nlos = qmap_hdr_v5_5::__bf_get_num_nlos((((&raw mut (*(qmap_hdr)).qmap5_5)) as *const qmap_hdr_v5_5));
    (*(qmap_data_rslt)).inc_ip_id = qmap_hdr_v5_5::__bf_get_inc_ip_id((((&raw mut (*(qmap_hdr)).qmap5_5)) as *const qmap_hdr_v5_5));
    (*(qmap_data_rslt)).rnd_ip_id = qmap_hdr_v5_5::__bf_get_rnd_ip_id((((&raw mut (*(qmap_hdr)).qmap5_5)) as *const qmap_hdr_v5_5));
    (*(qmap_data_rslt)).close_value = qmap_hdr_v5_5::__bf_get_close_value((((&raw mut (*(qmap_hdr)).qmap5_5)) as *const qmap_hdr_v5_5));
    (*(qmap_data_rslt)).close_type = qmap_hdr_v5_5::__bf_get_close_type((((&raw mut (*(qmap_hdr)).qmap5_5)) as *const qmap_hdr_v5_5));
    (*(qmap_data_rslt)).vcid = qmap_hdr_v5_5::__bf_get_vcid((((&raw mut (*(qmap_hdr)).qmap5_5)) as *const qmap_hdr_v5_5));
}

// source line 2746
unsafe extern "C" fn ipahal_qmap_init(mut ipa_hw_type: u32) -> i32 {
    let mut zero_obj: ipahal_qmap_parse_s = core::mem::zeroed::<ipahal_qmap_parse_s>();
    let mut i: i32 = 0 as i32;
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Entry - HW_TYPE=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_qmap_init\0".as_ptr()) as *const u8), (2752 as i32), ipa_hw_type);
            }
        }
    }
    if ((((ipa_hw_type) < ((0 as u32)))) || (((ipa_hw_type) >= ((((26 as i32)) as u32))))) {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d invalid IPA HW type (%d)\n\0".as_ptr()) as *const u8), ((b"ipahal_qmap_init\0".as_ptr()) as *const u8), (2755 as i32), ipa_hw_type) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d invalid IPA HW type (%d)\n\0".as_ptr()) as *const u8), ((b"ipahal_qmap_init\0".as_ptr()) as *const u8), (2755 as i32), ipa_hw_type);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d invalid IPA HW type (%d)\n\0".as_ptr()) as *const u8), ((b"ipahal_qmap_init\0".as_ptr()) as *const u8), (2755 as i32), ipa_hw_type);
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    memset((((((&raw mut (zero_obj))) as *mut ipahal_qmap_parse_s)) as *mut core::ffi::c_void), (0 as i32), (8u64));
    {
        i = (17 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((25 as i32)))) { break '__kf_loop_1; }
            if ((memcmp((((((((((&raw mut (ipahal_qmap_parse_tbl))) as *mut ipahal_qmap_parse_s)).wrapping_offset((((i).wrapping_add((1 as i32)))) as isize))) as *mut ipahal_qmap_parse_s)) as *const core::ffi::c_void), (((((&raw mut (zero_obj))) as *mut ipahal_qmap_parse_s)) as *const core::ffi::c_void), (8u64))) == ((0 as i32))) {
                memcpy((((((((((&raw mut (ipahal_qmap_parse_tbl))) as *mut ipahal_qmap_parse_s)).wrapping_offset((((i).wrapping_add((1 as i32)))) as isize))) as *mut ipahal_qmap_parse_s)) as *mut core::ffi::c_void), (((((((((&raw mut (ipahal_qmap_parse_tbl))) as *mut ipahal_qmap_parse_s)).wrapping_offset((i) as isize))) as *mut ipahal_qmap_parse_s)) as *const core::ffi::c_void), (8u64));
            } else {
                if ((((match (((*((((&raw mut (ipahal_qmap_parse_tbl))) as *mut ipahal_qmap_parse_s)).wrapping_offset((((i).wrapping_add((1 as i32)))) as isize))).parse) { Some(__f) => __f as usize, None => 0usize }) as u64)) == ((0 as u64))) {
                    {
                        { {
}
_printk(((b"\x013ipahal %s:%d QMAP parse table missing parse function ipa_ver=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_qmap_init\0".as_ptr()) as *const u8), (2774 as i32), ((i).wrapping_add((1 as i32)))) };
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d QMAP parse table missing parse function ipa_ver=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_qmap_init\0".as_ptr()) as *const u8), (2774 as i32), ((i).wrapping_add((1 as i32))));
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d QMAP parse table missing parse function ipa_ver=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_qmap_init\0".as_ptr()) as *const u8), (2774 as i32), ((i).wrapping_add((1 as i32))));
                            }
                        }
                    }
                    { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipahal_136();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
                }
            }
        }
    }
    return (0 as i32);
}

// source line 2801
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipahal_qmap_parse(mut unparsed_qmap: *const core::ffi::c_void, mut qmap_data_rslt: *mut qmap_hdr_data) -> i32 {
    let mut qmap_hdr: qmap_hdr_u = core::mem::zeroed::<qmap_hdr_u>();
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Parse qmap/coal header\n\0".as_ptr()) as *const u8), ((b"ipahal_qmap_parse\0".as_ptr()) as *const u8), (2807 as i32));
            }
        }
    }
    if (((!(!(unparsed_qmap).is_null()))) || ((!(!(qmap_data_rslt).is_null())))) {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d Input Error: unparsed_qmap=%pK qmap_data_rslt=%pK\n\0".as_ptr()) as *const u8), ((b"ipahal_qmap_parse\0".as_ptr()) as *const u8), (2812 as i32), unparsed_qmap, qmap_data_rslt) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Input Error: unparsed_qmap=%pK qmap_data_rslt=%pK\n\0".as_ptr()) as *const u8), ((b"ipahal_qmap_parse\0".as_ptr()) as *const u8), (2812 as i32), unparsed_qmap, qmap_data_rslt);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Input Error: unparsed_qmap=%pK qmap_data_rslt=%pK\n\0".as_ptr()) as *const u8), ((b"ipahal_qmap_parse\0".as_ptr()) as *const u8), (2812 as i32), unparsed_qmap, qmap_data_rslt);
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(ipahal_ctx)).hw_type) < ((((17 as i32)) as u32))) {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d Unsupported qmap parse for IPA HW type (%d)\n\0".as_ptr()) as *const u8), ((b"ipahal_qmap_parse\0".as_ptr()) as *const u8), (2819 as i32), (*(ipahal_ctx)).hw_type) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Unsupported qmap parse for IPA HW type (%d)\n\0".as_ptr()) as *const u8), ((b"ipahal_qmap_parse\0".as_ptr()) as *const u8), (2819 as i32), (*(ipahal_ctx)).hw_type);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Unsupported qmap parse for IPA HW type (%d)\n\0".as_ptr()) as *const u8), ((b"ipahal_qmap_parse\0".as_ptr()) as *const u8), (2819 as i32), (*(ipahal_ctx)).hw_type);
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    ipahal_qmap_ntoh(unparsed_qmap, (((&raw mut (qmap_hdr))) as *mut qmap_hdr_u));
    ((((*((((&raw mut (ipahal_qmap_parse_tbl))) as *mut ipahal_qmap_parse_s)).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))).parse).unwrap_unchecked())((((&raw mut (qmap_hdr))) as *mut qmap_hdr_u), qmap_data_rslt);
    return (0 as i32);
}

