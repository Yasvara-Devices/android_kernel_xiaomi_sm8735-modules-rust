// ===========================================================================
// LAYER 1: Module Core Logic — ipa_hdr
// Source: qcom/opensource/dataipa/drivers/platform/msm/ipa/ipa_v3/ipa_hdr.c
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
    pub static ipa_hdr_bin_sz: [u32; 6] = unsafe { { let mut __init: [u32; 6] = core::mem::zeroed();
__init[0] = (((8 as i32)) as u32);
__init[1] = (((16 as i32)) as u32);
__init[2] = (((24 as i32)) as u32);
__init[3] = (((36 as i32)) as u32);
__init[4] = (((64 as i32)) as u32);
__init[5] = (((128 as i32)) as u32);
__init } };
    pub static ipa_hdr_proc_ctx_bin_sz: [u32; 2] = unsafe { { let mut __init: [u32; 2] = core::mem::zeroed();
__init[0] = (((32 as i32)) as u32);
__init[1] = (((64 as i32)) as u32);
__init } };
}
use __globals::ipa_hdr_bin_sz;
use __globals::ipa_hdr_proc_ctx_bin_sz;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa3_add_hdr_hpc: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa3_add_hdr_hpc ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa3_del_hdr_hpc: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa3_del_hdr_hpc ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_add_hdr: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_add_hdr ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_del_hdr: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_del_hdr ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa3_del_hdr_proc_ctx: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa3_del_hdr_proc_ctx ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa3_commit_hdr: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa3_commit_hdr ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa3_reset_hdr: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa3_reset_hdr ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_get_hdr: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_get_hdr ; .previous");

// source line 26
unsafe extern "C" fn ipa3_generate_hdr_hw_tbl(mut loc: u32, mut mem: *mut ipa_mem_buffer) -> i32 {
    let mut entry: *mut ipa3_hdr_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_hdr_entry);
    let mut flag: u32 = 0 as u32;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                flag = (3264 as u32);
                (*(mem)).size = (if (((*((((&raw mut (*(ipa3_ctx)).hdr_tbl)) as *mut ipa3_hdr_tbl)).wrapping_offset((loc) as isize))).end) != 0 { ((*((((&raw mut (*(ipa3_ctx)).hdr_tbl)) as *mut ipa3_hdr_tbl)).wrapping_offset((loc) as isize))).end } else { (*((((&raw const (ipa_hdr_bin_sz))) as *const u32)).wrapping_offset(((0 as i32)) as isize)) });
                if (((*(mem)).size) == ((0 as u32))) {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d %s hdr tbl empty\n\0".as_ptr()) as *const u8), ((b"ipa3_generate_hdr_hw_tbl\0".as_ptr()) as *const u8), (34 as i32), (if ((loc) == ((0 as u32))) { ((b"SRAM\0".as_ptr()) as *mut u8) } else { ((b"DDR\0".as_ptr()) as *mut u8) })) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d %s hdr tbl empty\n\0".as_ptr()) as *const u8), ((b"ipa3_generate_hdr_hw_tbl\0".as_ptr()) as *const u8), (34 as i32), (if ((loc) == ((0 as u32))) { ((b"SRAM\0".as_ptr()) as *mut u8) } else { ((b"DDR\0".as_ptr()) as *mut u8) }));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d %s hdr tbl empty\n\0".as_ptr()) as *const u8), ((b"ipa3_generate_hdr_hw_tbl\0".as_ptr()) as *const u8), (34 as i32), (if ((loc) == ((0 as u32))) { ((b"SRAM\0".as_ptr()) as *mut u8) } else { ((b"DDR\0".as_ptr()) as *mut u8) }));
                                }
                            }
                        }
                    }
                    return ((1 as i32)).wrapping_neg();
                }
                {
                    (0 as i32);
                    if !(ipa3_ctx).is_null() {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d tbl_sz=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_generate_hdr_hw_tbl\0".as_ptr()) as *const u8), (37 as i32), (*(mem)).size);
                        }
                    }
                }
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: alloc
            1 => {
                (*(mem)).base = dma_alloc_coherent((*(ipa3_ctx)).pdev, (((*(mem)).size) as u64), (((&raw mut (*(mem)).phys_base)) as *mut u64), flag);
                if (!(!((*(mem)).base).is_null())) {
                    if ((flag) == ((3264 as u32))) {
                        flag = (2080 as u32);
                        __kforge_lbl = 1; continue '__kforge_sm;
                    }
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d fail to alloc DMA buff of size %d\n\0".as_ptr()) as *const u8), ((b"ipa3_generate_hdr_hw_tbl\0".as_ptr()) as *const u8), (47 as i32), (*(mem)).size) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to alloc DMA buff of size %d\n\0".as_ptr()) as *const u8), ((b"ipa3_generate_hdr_hw_tbl\0".as_ptr()) as *const u8), (47 as i32), (*(mem)).size);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to alloc DMA buff of size %d\n\0".as_ptr()) as *const u8), ((b"ipa3_generate_hdr_hw_tbl\0".as_ptr()) as *const u8), (47 as i32), (*(mem)).size);
                                }
                            }
                        }
                    }
                    return ((12 as i32)).wrapping_neg();
                }
                {
                    entry = { {
}
((((((((*((((&raw mut ((*((((&raw mut (*(ipa3_ctx)).hdr_tbl)) as *mut ipa3_hdr_tbl)).wrapping_offset((loc) as isize))).head_hdr_entry_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_hdr_entry) };
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut ipa3_hdr_entry = { {
}
(((((((((*(entry)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_hdr_entry) }; entry = __v; __v }; }
                        if !((!((list_is_head((((((&raw mut (*(entry)).link)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((((&raw mut (*(ipa3_ctx)).hdr_tbl)) as *mut ipa3_hdr_tbl)).wrapping_offset((loc) as isize))).head_hdr_entry_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                        {
                            (0 as i32);
                            if !(ipa3_ctx).is_null() {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d hdr of len %d ofst=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_generate_hdr_hw_tbl\0".as_ptr()) as *const u8), (53 as i32), (*(entry)).hdr_len, (*((*(entry)).offset_entry)).offset);
                                }
                            }
                        }
                        if core::hint::unlikely((((!(!((*(entry)).offset_entry).is_null()))) || ((((*(entry)).hdr_len) > ((*((((&raw const (ipa_hdr_bin_sz))) as *const u32)).wrapping_offset(((5 as i32)) as isize))))))) {
                            {
                                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_generate_hdr_hw_tbl\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d Invalid hdr entry\n\0".as_ptr()) as *const u8), ((b"ipa3_generate_hdr_hw_tbl\0".as_ptr()) as *const u8), (57 as i32)) };
}
 };
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Invalid hdr entry\n\0".as_ptr()) as *const u8), ((b"ipa3_generate_hdr_hw_tbl\0".as_ptr()) as *const u8), (57 as i32));
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Invalid hdr entry\n\0".as_ptr()) as *const u8), ((b"ipa3_generate_hdr_hw_tbl\0".as_ptr()) as *const u8), (57 as i32));
                                        }
                                    }
                                }
                            }
                            return ((22 as i32)).wrapping_neg();
                        }
                        ipahal_cp_hdr_to_hw_buff((*(mem)).base, (*((*(entry)).offset_entry)).offset, (((&raw mut (*(entry)).hdr)) as *mut u8), (*(entry)).hdr_len);
                    }
                }
                return (0 as i32);
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 68
unsafe extern "C" fn ipa3_hdr_proc_ctx_to_hw_format(mut mem: *mut ipa_mem_buffer, mut hdr_sys_addr: u64) -> i32 {
    let mut entry: *mut ipa3_hdr_proc_ctx_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_hdr_proc_ctx_entry);
    let mut ret: i32 = 0 as i32;
    let mut ep: i32 = 0 as i32;
    let mut cfg_ptr: *mut ipa_ep_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ep_cfg);
    let mut l2p_hdr_rm_ptr: *mut ipa_l2tp_header_remove_procparams = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_l2tp_header_remove_procparams);
    let mut hdr_lcl_addr: u32 = (((((((*(ipa3_ctx)).ipa_wrapper_base).wrapping_add((*((*(ipa3_ctx)).ctrl)).ipa_reg_base_ofst))).wrapping_add(ipahal_get_reg_n_ofst((((64 as i32)) as u32), (({ let __a: i32 = (((*(ipa3_ctx)).smem_restricted_bytes) as i32); let __b: i32 = (4 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u32))))).wrapping_add((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).apps_hdr_ofst));
    {
        entry = { {
}
((((((((*((((&raw mut ((*(ipa3_ctx)).hdr_proc_ctx_tbl).head_proc_ctx_entry_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_hdr_proc_ctx_entry) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut ipa3_hdr_proc_ctx_entry = { {
}
(((((((((*(entry)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_hdr_proc_ctx_entry) }; entry = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(entry)).link)) as *mut list_head)) as *const list_head), (((((&raw mut ((*(ipa3_ctx)).hdr_proc_ctx_tbl).head_proc_ctx_entry_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d processing type %d ofst=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_hdr_proc_ctx_to_hw_format\0".as_ptr()) as *const u8), (88 as i32), (*(entry)).r#type, (*((*(entry)).offset_entry)).offset);
                    }
                }
            }
            if (((*(entry)).l2tp_params).is_dst_pipe_valid) != 0 {
                ep = ipa_get_ep_mapping(((*(entry)).l2tp_params).dst_pipe);
                if ((ep) >= ((0 as i32))) {
                    cfg_ptr = (((&raw mut ((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ep) as isize))).cfg)) as *mut ipa_ep_cfg);
                    l2p_hdr_rm_ptr = (((&raw mut ((*(entry)).l2tp_params).hdr_remove_param)) as *mut ipa_l2tp_header_remove_procparams);
                    ipa_l2tp_header_remove_procparams::__bf_set_hdr_ofst_pkt_size_valid(((l2p_hdr_rm_ptr) as *mut ipa_l2tp_header_remove_procparams), ((*(cfg_ptr)).hdr).hdr_ofst_pkt_size_valid);
                    ipa_l2tp_header_remove_procparams::__bf_set_hdr_ofst_pkt_size(((l2p_hdr_rm_ptr) as *mut ipa_l2tp_header_remove_procparams), ((*(cfg_ptr)).hdr).hdr_ofst_pkt_size);
                    ipa_l2tp_header_remove_procparams::__bf_set_hdr_endianness(((l2p_hdr_rm_ptr) as *mut ipa_l2tp_header_remove_procparams), (((if (((((*(cfg_ptr)).hdr_ext).hdr_little_endian) as i32)) != 0 { (0 as i32) } else { (1 as i32) })) as u32));
                }
            }
            if core::hint::unlikely((((((((!(!((*(entry)).hdr).is_null()))) || ((!(!((*((*(entry)).hdr)).offset_entry).is_null()))))) || ((!(!((*(entry)).offset_entry).is_null()))))) || ((((*((*(entry)).hdr)).hdr_len) > ((*((((&raw const (ipa_hdr_bin_sz))) as *const u32)).wrapping_offset(((5 as i32)) as isize))))))) {
                {
                    { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_hdr_proc_ctx_to_hw_format\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d Found invalid hdr entry\n\0".as_ptr()) as *const u8), ((b"ipa3_hdr_proc_ctx_to_hw_format\0".as_ptr()) as *const u8), (111 as i32)) };
}
 };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Found invalid hdr entry\n\0".as_ptr()) as *const u8), ((b"ipa3_hdr_proc_ctx_to_hw_format\0".as_ptr()) as *const u8), (111 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Found invalid hdr entry\n\0".as_ptr()) as *const u8), ((b"ipa3_hdr_proc_ctx_to_hw_format\0".as_ptr()) as *const u8), (111 as i32));
                            }
                        }
                    }
                }
                return ((22 as i32)).wrapping_neg();
            }
            ret = ipahal_cp_proc_ctx_to_hw_buff((*(entry)).r#type, (*(mem)).base, (*((*(entry)).offset_entry)).offset, (*((*(entry)).hdr)).hdr_len, (if ((((*((*(entry)).hdr)).is_lcl) as i32)) != 0 { ((hdr_lcl_addr) as u64) } else { hdr_sys_addr }), (*((*(entry)).hdr)).offset_entry, (((&raw mut (*(entry)).l2tp_params)) as *mut ipa_l2tp_hdr_proc_ctx_params), (((&raw mut (*(entry)).eogre_params)) as *mut ipa_eogre_hdr_proc_ctx_params), (((&raw mut (*(entry)).generic_params)) as *mut ipa_eth_II_to_eth_II_ex_procparams), (*(ipa3_ctx)).use_64_bit_dma_mask);
            if (ret) != 0 {
                return ret;
            }
        }
    }
    return (0 as i32);
}

// source line 140
unsafe extern "C" fn ipa3_generate_hdr_proc_ctx_hw_tbl(mut hdr_sys_addr: u64, mut mem: *mut ipa_mem_buffer, mut aligned_mem: *mut ipa_mem_buffer) -> i32 {
    let mut flag: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                flag = (3264 as u32);
                (*(mem)).size = { let __kf_elvis = ((*(ipa3_ctx)).hdr_proc_ctx_tbl).end; if (__kf_elvis) != 0 { __kf_elvis } else { (((4 as i32)) as u32) } };
                { let __lp = ((&raw mut (*(mem)).size)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((8 as i32)) as u32)); *__lp = __nv; __nv };
                {
                    (0 as i32);
                    if !(ipa3_ctx).is_null() {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d tbl_sz=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_generate_hdr_proc_ctx_hw_tbl\0".as_ptr()) as *const u8), (151 as i32), ((*(ipa3_ctx)).hdr_proc_ctx_tbl).end);
                        }
                    }
                }
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: alloc
            1 => {
                (*(mem)).base = dma_alloc_coherent((*(ipa3_ctx)).pdev, (((*(mem)).size) as u64), (((&raw mut (*(mem)).phys_base)) as *mut u64), flag);
                if (!(!((*(mem)).base).is_null())) {
                    if ((flag) == ((3264 as u32))) {
                        flag = (2080 as u32);
                        __kforge_lbl = 1; continue '__kforge_sm;
                    }
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d fail to alloc DMA buff of size %d\n\0".as_ptr()) as *const u8), ((b"ipa3_generate_hdr_proc_ctx_hw_tbl\0".as_ptr()) as *const u8), (161 as i32), (*(mem)).size) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to alloc DMA buff of size %d\n\0".as_ptr()) as *const u8), ((b"ipa3_generate_hdr_proc_ctx_hw_tbl\0".as_ptr()) as *const u8), (161 as i32), (*(mem)).size);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to alloc DMA buff of size %d\n\0".as_ptr()) as *const u8), ((b"ipa3_generate_hdr_proc_ctx_hw_tbl\0".as_ptr()) as *const u8), (161 as i32), (*(mem)).size);
                                }
                            }
                        }
                    }
                    return ((12 as i32)).wrapping_neg();
                }
                (*(aligned_mem)).phys_base = (((((((*(mem)).phys_base).wrapping_add((((8 as i32)) as u64)))).wrapping_sub((((1 as i32)) as u64)))) & ((((!((7 as i32)))) as u64)));
                (*(aligned_mem)).base = ((((*(mem)).base) as *mut u8).wrapping_offset(((((*(aligned_mem)).phys_base).wrapping_sub((*(mem)).phys_base))) as isize) as *mut core::ffi::c_void);
                (*(aligned_mem)).size = (((*(mem)).size).wrapping_sub((((8 as i32)) as u32)));
                memset((*(aligned_mem)).base, (0 as i32), (((*(aligned_mem)).size) as u64));
                ret = ipa3_hdr_proc_ctx_to_hw_format(aligned_mem, hdr_sys_addr);
                if (ret) != 0 {
                    dma_free_coherent((*(ipa3_ctx)).pdev, (((*(mem)).size) as u64), (*(mem)).base, (*(mem)).phys_base);
                    return ret;
                }
                return ret;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 184
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __ipa_commit_hdr_v3_0() -> i32 {
    let mut desc: [ipa3_desc; 4] = core::mem::zeroed::<[ipa3_desc; 4]>();
    let mut hdr_mem: [ipa_mem_buffer; 2] = core::mem::zeroed::<[ipa_mem_buffer; 2]>();
    let mut ctx_mem: ipa_mem_buffer = core::mem::zeroed::<ipa_mem_buffer>();
    let mut aligned_ctx_mem: ipa_mem_buffer = core::mem::zeroed::<ipa_mem_buffer>();
    let mut dma_cmd_hdr: ipahal_imm_cmd_dma_shared_mem = core::mem::zeroed::<ipahal_imm_cmd_dma_shared_mem>();
    let mut dma_cmd_ctx: ipahal_imm_cmd_dma_shared_mem = core::mem::zeroed::<ipahal_imm_cmd_dma_shared_mem>();
    let mut reg_write_cmd: ipahal_imm_cmd_register_write = core::mem::zeroed::<ipahal_imm_cmd_register_write>();
    let mut hdr_init_cmd: ipahal_imm_cmd_hdr_init_system = core::mem::zeroed::<ipahal_imm_cmd_hdr_init_system>();
    let mut hdr_cmd_pyld: [*mut ipahal_imm_cmd_pyld; 2] = core::mem::zeroed::<[*mut ipahal_imm_cmd_pyld; 2]>();
    let mut ctx_cmd_pyld: *mut ipahal_imm_cmd_pyld = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_imm_cmd_pyld);
    let mut coal_cmd_pyld: *mut ipahal_imm_cmd_pyld = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_imm_cmd_pyld);
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut num_cmd: i32 = 0 as i32;
    let mut hdr_tbl_size: u32 = 0 as u32;
    let mut proc_ctx_size: u32 = 0 as u32;
    let mut proc_ctx_ofst: u32 = 0 as u32;
    let mut proc_ctx_size_ddr: u32 = 0 as u32;
    let mut reg_write_coal_close: ipahal_imm_cmd_register_write = core::mem::zeroed::<ipahal_imm_cmd_register_write>();
    let mut valmask: ipahal_reg_valmask = core::mem::zeroed::<ipahal_reg_valmask>();
    let mut loc: u32 = 0 as u32;
    let mut offset: u32 = 0 as u32;
    '__lbl_end: {
        '__lbl_free_dma: {
            hdr_mem = { let mut __init: [ipa_mem_buffer; 2] = core::mem::zeroed();
__init };
            dma_cmd_hdr = { let mut __init: ipahal_imm_cmd_dma_shared_mem = core::mem::zeroed();
__init.system_addr = (0 as u64);
__init };
            dma_cmd_ctx = { let mut __init: ipahal_imm_cmd_dma_shared_mem = core::mem::zeroed();
__init.system_addr = (0 as u64);
__init };
            reg_write_cmd = { let mut __init: ipahal_imm_cmd_register_write = core::mem::zeroed();
__init.offset = (0 as u32);
__init };
            hdr_init_cmd = { let mut __init: ipahal_imm_cmd_hdr_init_system = core::mem::zeroed();
__init.hdr_table_addr = (0 as u64);
__init };
            hdr_cmd_pyld = { let mut __init: [*mut ipahal_imm_cmd_pyld; 2] = core::mem::zeroed();
__init[0] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_imm_cmd_pyld);
__init };
            ctx_cmd_pyld = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_imm_cmd_pyld);
            coal_cmd_pyld = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_imm_cmd_pyld);
            rc = ((14 as i32)).wrapping_neg();
            num_cmd = (0 as i32);
            memset((((((&raw mut (desc))) as *mut ipa3_desc)) as *mut core::ffi::c_void), (0 as i32), (312 as u64));
            {
                loc = (0 as u32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = loc; let __nv = (__old).wrapping_add(1); loc = __nv; __old }; }
                    if !(((loc) < ((((2 as i32)) as u32)))) { break '__kf_loop_1; }
                    hdr_tbl_size = (if ((loc) == ((0 as u32))) { (*((*((*(ipa3_ctx)).ctrl)).mem_partition)).apps_hdr_size } else { (*((*((*(ipa3_ctx)).ctrl)).mem_partition)).apps_hdr_size_ddr });
                    if (hdr_tbl_size) != 0 {
                        if (ipa3_generate_hdr_hw_tbl(loc, (((((((&raw mut (hdr_mem))) as *mut ipa_mem_buffer)).wrapping_offset((loc) as isize))) as *mut ipa_mem_buffer))) != 0 {
                            {
                                { {
}
_printk(((b"\x013ipa %s:%d fail to generate %s HDR HW TBL\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_hdr_v3_0\0".as_ptr()) as *const u8), (217 as i32), (if ((loc) == ((0 as u32))) { ((b"SRAM\0".as_ptr()) as *mut u8) } else { ((b"DDR\0".as_ptr()) as *mut u8) })) };
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to generate %s HDR HW TBL\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_hdr_v3_0\0".as_ptr()) as *const u8), (217 as i32), (if ((loc) == ((0 as u32))) { ((b"SRAM\0".as_ptr()) as *mut u8) } else { ((b"DDR\0".as_ptr()) as *mut u8) }));
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to generate %s HDR HW TBL\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_hdr_v3_0\0".as_ptr()) as *const u8), (217 as i32), (if ((loc) == ((0 as u32))) { ((b"SRAM\0".as_ptr()) as *mut u8) } else { ((b"DDR\0".as_ptr()) as *mut u8) }));
                                        }
                                    }
                                }
                            }
                            break '__lbl_end;
                        }
                        if ((((*((((&raw mut (hdr_mem))) as *mut ipa_mem_buffer)).wrapping_offset((loc) as isize))).size) > (hdr_tbl_size)) {
                            {
                                { {
}
_printk(((b"\x013ipa %s:%d %s HDR tbl too big needed %d avail %d\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_hdr_v3_0\0".as_ptr()) as *const u8), (224 as i32), (if ((loc) == ((0 as u32))) { ((b"SRAM\0".as_ptr()) as *mut u8) } else { ((b"DDR\0".as_ptr()) as *mut u8) }), ((*((((&raw mut (hdr_mem))) as *mut ipa_mem_buffer)).wrapping_offset((loc) as isize))).size, hdr_tbl_size) };
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d %s HDR tbl too big needed %d avail %d\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_hdr_v3_0\0".as_ptr()) as *const u8), (224 as i32), (if ((loc) == ((0 as u32))) { ((b"SRAM\0".as_ptr()) as *mut u8) } else { ((b"DDR\0".as_ptr()) as *mut u8) }), ((*((((&raw mut (hdr_mem))) as *mut ipa_mem_buffer)).wrapping_offset((loc) as isize))).size, hdr_tbl_size);
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d %s HDR tbl too big needed %d avail %d\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_hdr_v3_0\0".as_ptr()) as *const u8), (224 as i32), (if ((loc) == ((0 as u32))) { ((b"SRAM\0".as_ptr()) as *mut u8) } else { ((b"DDR\0".as_ptr()) as *mut u8) }), ((*((((&raw mut (hdr_mem))) as *mut ipa_mem_buffer)).wrapping_offset((loc) as isize))).size, hdr_tbl_size);
                                        }
                                    }
                                }
                            }
                            break '__lbl_free_dma;
                        }
                    }
                }
            }
            if ((((ipa_get_ep_mapping((((95 as i32)) as u32))) != (((1 as i32)).wrapping_neg()))) && ((!((*(ipa3_ctx)).ulso_wa)))) {
                offset = (0 as u32);
                i = ipa_get_ep_mapping((((95 as i32)) as u32));
                (reg_write_coal_close).skip_pipeline_clear = ((0 as i32)) != 0;
                (reg_write_coal_close).pipeline_clear_options = (0 as u32);
                if (((*(ipa3_ctx)).ipa_hw_type) < ((((21 as i32)) as u32))) {
                    offset = ipahal_get_reg_ofst((((44 as i32)) as u32));
                } else {
                    offset = ipahal_get_ep_reg_offset((((133 as i32)) as u32), ((i) as u32));
                }
                (reg_write_coal_close).offset = offset;
                ipahal_get_aggr_force_close_valmask(i, (((&raw mut (valmask))) as *mut ipahal_reg_valmask));
                (reg_write_coal_close).value = (valmask).val;
                (reg_write_coal_close).value_mask = (valmask).mask;
                coal_cmd_pyld = ipahal_construct_imm_cmd((((7 as i32)) as u32), (((((&raw mut (reg_write_coal_close))) as *mut ipahal_imm_cmd_register_write)) as *const core::ffi::c_void), ((0 as i32)) != 0);
                if (!(!(coal_cmd_pyld).is_null())) {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d failed to construct coal close IC\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_hdr_v3_0\0".as_ptr()) as *const u8), (252 as i32)) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to construct coal close IC\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_hdr_v3_0\0".as_ptr()) as *const u8), (252 as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to construct coal close IC\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_hdr_v3_0\0".as_ptr()) as *const u8), (252 as i32));
                                }
                            }
                        }
                    }
                    break '__lbl_end;
                }
                ipa3_init_imm_cmd_desc((((((((&raw mut (desc))) as *mut ipa3_desc)).wrapping_offset((num_cmd) as isize))) as *mut ipa3_desc), coal_cmd_pyld);
                { let __old = num_cmd; let __nv = (__old).wrapping_add(1); num_cmd = __nv; __nv };
            }
            if ((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).apps_hdr_size) != 0 {
                (dma_cmd_hdr).is_read = ((0 as i32)) != 0;
                (dma_cmd_hdr).skip_pipeline_clear = ((0 as i32)) != 0;
                (dma_cmd_hdr).pipeline_clear_options = (0 as u32);
                (dma_cmd_hdr).system_addr = ((*((((&raw mut (hdr_mem))) as *mut ipa_mem_buffer)).wrapping_offset(((0 as i32)) as isize))).phys_base;
                (dma_cmd_hdr).size = ((*((((&raw mut (hdr_mem))) as *mut ipa_mem_buffer)).wrapping_offset(((0 as i32)) as isize))).size;
                (dma_cmd_hdr).local_addr = (((((*(ipa3_ctx)).smem_restricted_bytes) as u32)).wrapping_add((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).apps_hdr_ofst));
                (*((((&raw mut (hdr_cmd_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset(((0 as i32)) as isize)) = ipahal_construct_imm_cmd((((11 as i32)) as u32), (((((&raw mut (dma_cmd_hdr))) as *mut ipahal_imm_cmd_dma_shared_mem)) as *const core::ffi::c_void), ((0 as i32)) != 0);
                if (!(!((*((((&raw mut (hdr_cmd_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset(((0 as i32)) as isize))).is_null())) {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d fail construct dma_shared_mem cmd\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_hdr_v3_0\0".as_ptr()) as *const u8), (272 as i32)) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail construct dma_shared_mem cmd\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_hdr_v3_0\0".as_ptr()) as *const u8), (272 as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail construct dma_shared_mem cmd\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_hdr_v3_0\0".as_ptr()) as *const u8), (272 as i32));
                                }
                            }
                        }
                    }
                    break '__lbl_end;
                }
                ipa3_init_imm_cmd_desc((((((((&raw mut (desc))) as *mut ipa3_desc)).wrapping_offset((num_cmd) as isize))) as *mut ipa3_desc), (*((((&raw mut (hdr_cmd_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset(((0 as i32)) as isize)));
                { let __old = num_cmd; let __nv = (__old).wrapping_add(1); num_cmd = __nv; __nv };
            }
            if ((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).apps_hdr_size_ddr) != 0 {
                (hdr_init_cmd).hdr_table_addr = ((*((((&raw mut (hdr_mem))) as *mut ipa_mem_buffer)).wrapping_offset(((1 as i32)) as isize))).phys_base;
                (*((((&raw mut (hdr_cmd_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset(((1 as i32)) as isize)) = ipahal_construct_imm_cmd((((6 as i32)) as u32), (((((&raw mut (hdr_init_cmd))) as *mut ipahal_imm_cmd_hdr_init_system)) as *const core::ffi::c_void), ((0 as i32)) != 0);
                if (!(!((*((((&raw mut (hdr_cmd_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset(((1 as i32)) as isize))).is_null())) {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d fail construct hdr_init_system cmd\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_hdr_v3_0\0".as_ptr()) as *const u8), (290 as i32)) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail construct hdr_init_system cmd\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_hdr_v3_0\0".as_ptr()) as *const u8), (290 as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail construct hdr_init_system cmd\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_hdr_v3_0\0".as_ptr()) as *const u8), (290 as i32));
                                }
                            }
                        }
                    }
                    break '__lbl_free_dma;
                }
                ipa3_init_imm_cmd_desc((((((((&raw mut (desc))) as *mut ipa3_desc)).wrapping_offset((num_cmd) as isize))) as *mut ipa3_desc), (*((((&raw mut (hdr_cmd_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset(((1 as i32)) as isize)));
                { let __old = num_cmd; let __nv = (__old).wrapping_add(1); num_cmd = __nv; __nv };
            }
            if (ipa3_generate_hdr_proc_ctx_hw_tbl(((*((((&raw mut (hdr_mem))) as *mut ipa_mem_buffer)).wrapping_offset(((1 as i32)) as isize))).phys_base, (((&raw mut (ctx_mem))) as *mut ipa_mem_buffer), (((&raw mut (aligned_ctx_mem))) as *mut ipa_mem_buffer))) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d fail to generate HDR PROC CTX HW TBL\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_hdr_v3_0\0".as_ptr()) as *const u8), (306 as i32)) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to generate HDR PROC CTX HW TBL\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_hdr_v3_0\0".as_ptr()) as *const u8), (306 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to generate HDR PROC CTX HW TBL\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_hdr_v3_0\0".as_ptr()) as *const u8), (306 as i32));
                            }
                        }
                    }
                }
                break '__lbl_end;
            }
            proc_ctx_size = (*((*((*(ipa3_ctx)).ctrl)).mem_partition)).apps_hdr_proc_ctx_size;
            proc_ctx_ofst = (*((*((*(ipa3_ctx)).ctrl)).mem_partition)).apps_hdr_proc_ctx_ofst;
            if (*(ipa3_ctx)).hdr_proc_ctx_tbl_lcl {
                if (((aligned_ctx_mem).size) > (proc_ctx_size)) {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d tbl too big needed %d avail %d\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_hdr_v3_0\0".as_ptr()) as *const u8), (316 as i32), (aligned_ctx_mem).size, proc_ctx_size) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d tbl too big needed %d avail %d\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_hdr_v3_0\0".as_ptr()) as *const u8), (316 as i32), (aligned_ctx_mem).size, proc_ctx_size);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d tbl too big needed %d avail %d\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_hdr_v3_0\0".as_ptr()) as *const u8), (316 as i32), (aligned_ctx_mem).size, proc_ctx_size);
                                }
                            }
                        }
                    }
                    break '__lbl_end;
                } else {
                    (dma_cmd_ctx).is_read = ((0 as i32)) != 0;
                    (dma_cmd_ctx).skip_pipeline_clear = ((0 as i32)) != 0;
                    (dma_cmd_ctx).pipeline_clear_options = (0 as u32);
                    (dma_cmd_ctx).system_addr = (aligned_ctx_mem).phys_base;
                    (dma_cmd_ctx).size = (aligned_ctx_mem).size;
                    (dma_cmd_ctx).local_addr = (((((*(ipa3_ctx)).smem_restricted_bytes) as u32)).wrapping_add(proc_ctx_ofst));
                    ctx_cmd_pyld = ipahal_construct_imm_cmd((((11 as i32)) as u32), (((((&raw mut (dma_cmd_ctx))) as *mut ipahal_imm_cmd_dma_shared_mem)) as *const core::ffi::c_void), ((0 as i32)) != 0);
                    if (!(!(ctx_cmd_pyld).is_null())) {
                        {
                            { {
}
_printk(((b"\x013ipa %s:%d fail construct dma_shared_mem cmd\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_hdr_v3_0\0".as_ptr()) as *const u8), (331 as i32)) };
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail construct dma_shared_mem cmd\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_hdr_v3_0\0".as_ptr()) as *const u8), (331 as i32));
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail construct dma_shared_mem cmd\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_hdr_v3_0\0".as_ptr()) as *const u8), (331 as i32));
                                    }
                                }
                            }
                        }
                        break '__lbl_end;
                    }
                }
            } else {
                proc_ctx_size_ddr = (*((*((*(ipa3_ctx)).ctrl)).mem_partition)).apps_hdr_proc_ctx_size_ddr;
                if (((aligned_ctx_mem).size) > (proc_ctx_size_ddr)) {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d tbl too big, needed %d avail %d\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_hdr_v3_0\0".as_ptr()) as *const u8), (340 as i32), (aligned_ctx_mem).size, proc_ctx_size_ddr) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d tbl too big, needed %d avail %d\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_hdr_v3_0\0".as_ptr()) as *const u8), (340 as i32), (aligned_ctx_mem).size, proc_ctx_size_ddr);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d tbl too big, needed %d avail %d\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_hdr_v3_0\0".as_ptr()) as *const u8), (340 as i32), (aligned_ctx_mem).size, proc_ctx_size_ddr);
                                }
                            }
                        }
                    }
                    break '__lbl_end;
                } else {
                    (reg_write_cmd).skip_pipeline_clear = ((0 as i32)) != 0;
                    (reg_write_cmd).pipeline_clear_options = (0 as u32);
                    (reg_write_cmd).offset = ipahal_get_reg_ofst((((71 as i32)) as u32));
                    (reg_write_cmd).value = (((aligned_ctx_mem).phys_base) as u32);
                    (reg_write_cmd).value_mask = (((!((7 as i32)))) as u32);
                    ctx_cmd_pyld = ipahal_construct_imm_cmd((((7 as i32)) as u32), (((((&raw mut (reg_write_cmd))) as *mut ipahal_imm_cmd_register_write)) as *const core::ffi::c_void), ((0 as i32)) != 0);
                    if (!(!(ctx_cmd_pyld).is_null())) {
                        {
                            { {
}
_printk(((b"\x013ipa %s:%d fail construct register_write cmd\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_hdr_v3_0\0".as_ptr()) as *const u8), (356 as i32)) };
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail construct register_write cmd\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_hdr_v3_0\0".as_ptr()) as *const u8), (356 as i32));
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail construct register_write cmd\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_hdr_v3_0\0".as_ptr()) as *const u8), (356 as i32));
                                    }
                                }
                            }
                        }
                        break '__lbl_end;
                    }
                }
            }
            ipa3_init_imm_cmd_desc((((((((&raw mut (desc))) as *mut ipa3_desc)).wrapping_offset((num_cmd) as isize))) as *mut ipa3_desc), ctx_cmd_pyld);
            { let __old = num_cmd; let __nv = (__old).wrapping_add(1); num_cmd = __nv; __nv };
            if (ipa3_send_cmd(((num_cmd) as u16), (((&raw mut (desc))) as *mut ipa3_desc))) != 0 {
                { {
}
_printk(((b"\x013ipa %s:%d fail to send immediate command\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_hdr_v3_0\0".as_ptr()) as *const u8), (366 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to send immediate command\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_hdr_v3_0\0".as_ptr()) as *const u8), (366 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to send immediate command\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_hdr_v3_0\0".as_ptr()) as *const u8), (366 as i32));
                        }
                    }
                }
            } else {
                rc = (0 as i32);
            }
            if (((!((rc) != 0))) && (!(((*((((&raw mut (hdr_mem))) as *mut ipa_mem_buffer)).wrapping_offset(((1 as i32)) as isize))).base).is_null())) {
                if (((*(ipa3_ctx)).hdr_sys_mem).phys_base) != 0 {
                    dma_free_coherent((*(ipa3_ctx)).pdev, ((((*(ipa3_ctx)).hdr_sys_mem).size) as u64), ((*(ipa3_ctx)).hdr_sys_mem).base, ((*(ipa3_ctx)).hdr_sys_mem).phys_base);
                }
                (*(ipa3_ctx)).hdr_sys_mem = (*((((&raw mut (hdr_mem))) as *mut ipa_mem_buffer)).wrapping_offset(((1 as i32)) as isize));
            } else {
                dma_free_coherent((*(ipa3_ctx)).pdev, ((((*((((&raw mut (hdr_mem))) as *mut ipa_mem_buffer)).wrapping_offset(((1 as i32)) as isize))).size) as u64), ((*((((&raw mut (hdr_mem))) as *mut ipa_mem_buffer)).wrapping_offset(((1 as i32)) as isize))).base, ((*((((&raw mut (hdr_mem))) as *mut ipa_mem_buffer)).wrapping_offset(((1 as i32)) as isize))).phys_base);
            }
            if (*(ipa3_ctx)).hdr_proc_ctx_tbl_lcl {
                dma_free_coherent((*(ipa3_ctx)).pdev, (((ctx_mem).size) as u64), (ctx_mem).base, (ctx_mem).phys_base);
            } else {
                if (!((rc) != 0)) {
                    if (((*(ipa3_ctx)).hdr_proc_ctx_mem).phys_base) != 0 {
                        dma_free_coherent((*(ipa3_ctx)).pdev, ((((*(ipa3_ctx)).hdr_proc_ctx_mem).size) as u64), ((*(ipa3_ctx)).hdr_proc_ctx_mem).base, ((*(ipa3_ctx)).hdr_proc_ctx_mem).phys_base);
                    }
                    (*(ipa3_ctx)).hdr_proc_ctx_mem = ctx_mem;
                } else {
                    dma_free_coherent((*(ipa3_ctx)).pdev, (((ctx_mem).size) as u64), (ctx_mem).base, (ctx_mem).phys_base);
                }
            }
            break '__lbl_end;
        } // label: free_dma
        if !(((*((((&raw mut (hdr_mem))) as *mut ipa_mem_buffer)).wrapping_offset(((1 as i32)) as isize))).base).is_null() {
            dma_free_coherent((*(ipa3_ctx)).pdev, ((((*((((&raw mut (hdr_mem))) as *mut ipa_mem_buffer)).wrapping_offset(((1 as i32)) as isize))).size) as u64), ((*((((&raw mut (hdr_mem))) as *mut ipa_mem_buffer)).wrapping_offset(((1 as i32)) as isize))).base, ((*((((&raw mut (hdr_mem))) as *mut ipa_mem_buffer)).wrapping_offset(((1 as i32)) as isize))).phys_base);
        }
    } // label: end
    if !(((*((((&raw mut (hdr_mem))) as *mut ipa_mem_buffer)).wrapping_offset(((0 as i32)) as isize))).base).is_null() {
        dma_free_coherent((*(ipa3_ctx)).pdev, ((((*((((&raw mut (hdr_mem))) as *mut ipa_mem_buffer)).wrapping_offset(((0 as i32)) as isize))).size) as u64), ((*((((&raw mut (hdr_mem))) as *mut ipa_mem_buffer)).wrapping_offset(((0 as i32)) as isize))).base, ((*((((&raw mut (hdr_mem))) as *mut ipa_mem_buffer)).wrapping_offset(((0 as i32)) as isize))).phys_base);
    }
    if !(coal_cmd_pyld).is_null() {
        ipahal_destroy_imm_cmd(coal_cmd_pyld);
    }
    if !(ctx_cmd_pyld).is_null() {
        ipahal_destroy_imm_cmd(ctx_cmd_pyld);
    }
    if !((*((((&raw mut (hdr_cmd_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset(((1 as i32)) as isize))).is_null() {
        ipahal_destroy_imm_cmd((*((((&raw mut (hdr_cmd_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset(((1 as i32)) as isize)));
    }
    if !((*((((&raw mut (hdr_cmd_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset(((0 as i32)) as isize))).is_null() {
        ipahal_destroy_imm_cmd((*((((&raw mut (hdr_cmd_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset(((0 as i32)) as isize)));
    }
    return rc;
    0 as i32
}

// source line 435
unsafe extern "C" fn __ipa_add_hdr_proc_ctx(mut proc_ctx: *mut ipa_hdr_proc_ctx_add, mut add_ref_hdr: bool, mut user_only: bool) -> i32 {
    let mut hdr_entry: *mut ipa3_hdr_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_hdr_entry);
    let mut entry: *mut ipa3_hdr_proc_ctx_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_hdr_proc_ctx_entry);
    let mut offset: *mut ipa3_hdr_proc_ctx_offset_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_hdr_proc_ctx_offset_entry);
    let mut bin: u32 = 0 as u32;
    let mut htbl: *mut ipa3_hdr_proc_ctx_tbl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_hdr_proc_ctx_tbl);
    let mut id: i32 = 0 as i32;
    let mut needed_len: i32 = 0 as i32;
    let mut mem_size: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__5: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__6: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_bad_len: {
        '__lbl_ipa_insert_failed: {
            htbl = (((&raw mut (*(ipa3_ctx)).hdr_proc_ctx_tbl)) as *mut ipa3_hdr_proc_ctx_tbl);
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Add processing type %d hdr_hdl %d\n\0".as_ptr()) as *const u8), ((b"__ipa_add_hdr_proc_ctx\0".as_ptr()) as *const u8), (448 as i32), (*(proc_ctx)).r#type, (*(proc_ctx)).hdr_hdl);
                    }
                }
            }
            if (!((((((*(proc_ctx)).r#type) >= ((0 as u32)))) && ((((*(proc_ctx)).r#type) < ((((13 as i32)) as u32))))))) {
                {
                    { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"__ipa_add_hdr_proc_ctx\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d invalid processing type %d\n\0".as_ptr()) as *const u8), ((b"__ipa_add_hdr_proc_ctx\0".as_ptr()) as *const u8), (451 as i32), (*(proc_ctx)).r#type) };
}
 };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d invalid processing type %d\n\0".as_ptr()) as *const u8), ((b"__ipa_add_hdr_proc_ctx\0".as_ptr()) as *const u8), (451 as i32), (*(proc_ctx)).r#type);
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d invalid processing type %d\n\0".as_ptr()) as *const u8), ((b"__ipa_add_hdr_proc_ctx\0".as_ptr()) as *const u8), (451 as i32), (*(proc_ctx)).r#type);
                            }
                        }
                    }
                }
                return ((22 as i32)).wrapping_neg();
            }
            hdr_entry = ((ipa3_id_find((*(proc_ctx)).hdr_hdl)) as *mut ipa3_hdr_entry);
            if (!(!(hdr_entry).is_null())) {
                {
                    { static mut _rs__1: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"__ipa_add_hdr_proc_ctx\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d hdr_hdl is invalid\n\0".as_ptr()) as *const u8), ((b"__ipa_add_hdr_proc_ctx\0".as_ptr()) as *const u8), (457 as i32)) };
}
 };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d hdr_hdl is invalid\n\0".as_ptr()) as *const u8), ((b"__ipa_add_hdr_proc_ctx\0".as_ptr()) as *const u8), (457 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d hdr_hdl is invalid\n\0".as_ptr()) as *const u8), ((b"__ipa_add_hdr_proc_ctx\0".as_ptr()) as *const u8), (457 as i32));
                            }
                        }
                    }
                }
                return ((22 as i32)).wrapping_neg();
            }
            if (((*(hdr_entry)).cookie) != ((((1468208647 as i32)) as u32))) {
                {
                    { static mut _rs__2: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__2))) as *mut ratelimit_state), ((b"__ipa_add_hdr_proc_ctx\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d Invalid header cookie %u\n\0".as_ptr()) as *const u8), ((b"__ipa_add_hdr_proc_ctx\0".as_ptr()) as *const u8), (461 as i32), (*(hdr_entry)).cookie) };
}
 };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Invalid header cookie %u\n\0".as_ptr()) as *const u8), ((b"__ipa_add_hdr_proc_ctx\0".as_ptr()) as *const u8), (461 as i32), (*(hdr_entry)).cookie);
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Invalid header cookie %u\n\0".as_ptr()) as *const u8), ((b"__ipa_add_hdr_proc_ctx\0".as_ptr()) as *const u8), (461 as i32), (*(hdr_entry)).cookie);
                            }
                        }
                    }
                }
                (0 as i32);
                return ((22 as i32)).wrapping_neg();
            }
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Associated header is name=%s\n\0".as_ptr()) as *const u8), ((b"__ipa_add_hdr_proc_ctx\0".as_ptr()) as *const u8), (465 as i32), (((&raw mut (*(hdr_entry)).name)) as *mut u8));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Associated header is name=%s\n\0".as_ptr()) as *const u8), ((b"__ipa_add_hdr_proc_ctx\0".as_ptr()) as *const u8), (465 as i32), (((&raw mut (*(hdr_entry)).name)) as *mut u8));
                        }
                    }
                }
            }
            entry = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = kmem_cache_alloc_noprof((*(ipa3_ctx)).hdr_proc_ctx_cache, (3520 as u32));
    {
    }
} else {
    _res = kmem_cache_alloc_noprof((*(ipa3_ctx)).hdr_proc_ctx_cache, (3520 as u32));
}
_res } }) as *mut ipa3_hdr_proc_ctx_entry);
            if (!(!(entry).is_null())) {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d failed to alloc proc_ctx object\n\0".as_ptr()) as *const u8), ((b"__ipa_add_hdr_proc_ctx\0".as_ptr()) as *const u8), (469 as i32)) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to alloc proc_ctx object\n\0".as_ptr()) as *const u8), ((b"__ipa_add_hdr_proc_ctx\0".as_ptr()) as *const u8), (469 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to alloc proc_ctx object\n\0".as_ptr()) as *const u8), ((b"__ipa_add_hdr_proc_ctx\0".as_ptr()) as *const u8), (469 as i32));
                            }
                        }
                    }
                }
                return ((12 as i32)).wrapping_neg();
            }
            INIT_LIST_HEAD((((&raw mut (*(entry)).link)) as *mut list_head));
            (*(entry)).r#type = (*(proc_ctx)).r#type;
            (*(entry)).hdr = hdr_entry;
            (*(entry)).l2tp_params = (*(proc_ctx)).l2tp_params;
            (*(entry)).eogre_params = (*(proc_ctx)).eogre_params;
            (*(entry)).generic_params = (*(proc_ctx)).generic_params;
            if add_ref_hdr {
                { let __lp = ((&raw mut (*(hdr_entry)).ref_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            }
            (*(entry)).cookie = (((1468208648 as i32)) as u32);
            (*(entry)).ipacm_installed = user_only;
            needed_len = ipahal_get_proc_ctx_needed_len((*(proc_ctx)).r#type);
            if ((((needed_len) < ((0 as i32)))) || (((((((needed_len) as u32)) > ((*((((&raw const (ipa_hdr_proc_ctx_bin_sz))) as *const u32)).wrapping_offset(((0 as i32)) as isize))))) && (((((needed_len) as u32)) > ((*((((&raw const (ipa_hdr_proc_ctx_bin_sz))) as *const u32)).wrapping_offset(((1 as i32)) as isize)))))))) {
                {
                    { static mut _rs__3: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__3))) as *mut ratelimit_state), ((b"__ipa_add_hdr_proc_ctx\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d unexpected needed len %d\n\0".as_ptr()) as *const u8), ((b"__ipa_add_hdr_proc_ctx\0".as_ptr()) as *const u8), (491 as i32), needed_len) };
}
 };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d unexpected needed len %d\n\0".as_ptr()) as *const u8), ((b"__ipa_add_hdr_proc_ctx\0".as_ptr()) as *const u8), (491 as i32), needed_len);
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d unexpected needed len %d\n\0".as_ptr()) as *const u8), ((b"__ipa_add_hdr_proc_ctx\0".as_ptr()) as *const u8), (491 as i32), needed_len);
                            }
                        }
                    }
                }
                (0 as i32);
                break '__lbl_bad_len;
            }
            if ((((needed_len) as u32)) <= ((*((((&raw const (ipa_hdr_proc_ctx_bin_sz))) as *const u32)).wrapping_offset(((0 as i32)) as isize)))) {
                bin = (0 as u32);
            } else {
                bin = (((1 as i32)) as u32);
            }
            mem_size = (((if ((((*(ipa3_ctx)).hdr_proc_ctx_tbl_lcl) as i32)) != 0 { (*((*((*(ipa3_ctx)).ctrl)).mem_partition)).apps_hdr_proc_ctx_size } else { (*((*((*(ipa3_ctx)).ctrl)).mem_partition)).apps_hdr_proc_ctx_size_ddr })) as i32);
            if (list_empty((((((((((&raw mut (*(htbl)).head_free_offset_list)) as *mut list_head)).wrapping_offset((bin) as isize))) as *mut list_head)) as *const list_head))) != 0 {
                if (((((*(htbl)).end).wrapping_add((*((((&raw const (ipa_hdr_proc_ctx_bin_sz))) as *const u32)).wrapping_offset((bin) as isize))))) > (((mem_size) as u32))) {
                    {
                        { static mut _rs__4: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__4))) as *mut ratelimit_state), ((b"__ipa_add_hdr_proc_ctx\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d hdr proc ctx table overflow\n\0".as_ptr()) as *const u8), ((b"__ipa_add_hdr_proc_ctx\0".as_ptr()) as *const u8), (506 as i32)) };
}
 };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d hdr proc ctx table overflow\n\0".as_ptr()) as *const u8), ((b"__ipa_add_hdr_proc_ctx\0".as_ptr()) as *const u8), (506 as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d hdr proc ctx table overflow\n\0".as_ptr()) as *const u8), ((b"__ipa_add_hdr_proc_ctx\0".as_ptr()) as *const u8), (506 as i32));
                                }
                            }
                        }
                    }
                    break '__lbl_bad_len;
                }
                offset = (({ { let mut _res__5: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__6: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__5 = kmem_cache_alloc_noprof((*(ipa3_ctx)).hdr_proc_ctx_offset_cache, (3520 as u32));
    {
    }
} else {
    _res__5 = kmem_cache_alloc_noprof((*(ipa3_ctx)).hdr_proc_ctx_offset_cache, (3520 as u32));
}
_res__5 } }) as *mut ipa3_hdr_proc_ctx_offset_entry);
                if (!(!(offset).is_null())) {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d failed to alloc offset object\n\0".as_ptr()) as *const u8), ((b"__ipa_add_hdr_proc_ctx\0".as_ptr()) as *const u8), (513 as i32)) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to alloc offset object\n\0".as_ptr()) as *const u8), ((b"__ipa_add_hdr_proc_ctx\0".as_ptr()) as *const u8), (513 as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to alloc offset object\n\0".as_ptr()) as *const u8), ((b"__ipa_add_hdr_proc_ctx\0".as_ptr()) as *const u8), (513 as i32));
                                }
                            }
                        }
                    }
                    break '__lbl_bad_len;
                }
                INIT_LIST_HEAD((((&raw mut (*(offset)).link)) as *mut list_head));
                (*(offset)).offset = (*(htbl)).end;
                (*(offset)).bin = bin;
                (*(offset)).ipacm_installed = user_only;
                { let __lp = ((&raw mut (*(htbl)).end)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw const (ipa_hdr_proc_ctx_bin_sz))) as *const u32)).wrapping_offset((bin) as isize))); *__lp = __nv; __nv };
                list_add((((&raw mut (*(offset)).link)) as *mut list_head), (((((((&raw mut (*(htbl)).head_offset_list)) as *mut list_head)).wrapping_offset((bin) as isize))) as *mut list_head));
            } else {
                offset = { {
}
((((((((*((((((((&raw mut (*(htbl)).head_free_offset_list)) as *mut list_head)).wrapping_offset((bin) as isize))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_hdr_proc_ctx_offset_entry) };
                (*(offset)).ipacm_installed = user_only;
                list_move((((&raw mut (*(offset)).link)) as *mut list_head), (((((((&raw mut (*(htbl)).head_offset_list)) as *mut list_head)).wrapping_offset((bin) as isize))) as *mut list_head));
            }
            (*(entry)).offset_entry = offset;
            list_add((((&raw mut (*(entry)).link)) as *mut list_head), (((&raw mut (*(htbl)).head_proc_ctx_entry_list)) as *mut list_head));
            { let __lp = ((&raw mut (*(htbl)).proc_ctx_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d add proc ctx of sz=%d cnt=%d ofst=%d\n\0".as_ptr()) as *const u8), ((b"__ipa_add_hdr_proc_ctx\0".as_ptr()) as *const u8), (540 as i32), needed_len, (*(htbl)).proc_ctx_cnt, (*(offset)).offset);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d add proc ctx of sz=%d cnt=%d ofst=%d\n\0".as_ptr()) as *const u8), ((b"__ipa_add_hdr_proc_ctx\0".as_ptr()) as *const u8), (540 as i32), needed_len, (*(htbl)).proc_ctx_cnt, (*(offset)).offset);
                        }
                    }
                }
            }
            id = ipa3_id_alloc(((entry) as *mut core::ffi::c_void));
            if ((id) < ((0 as i32))) {
                {
                    { static mut _rs__7: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__7))) as *mut ratelimit_state), ((b"__ipa_add_hdr_proc_ctx\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d failed to alloc id\n\0".as_ptr()) as *const u8), ((b"__ipa_add_hdr_proc_ctx\0".as_ptr()) as *const u8), (544 as i32)) };
}
 };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to alloc id\n\0".as_ptr()) as *const u8), ((b"__ipa_add_hdr_proc_ctx\0".as_ptr()) as *const u8), (544 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to alloc id\n\0".as_ptr()) as *const u8), ((b"__ipa_add_hdr_proc_ctx\0".as_ptr()) as *const u8), (544 as i32));
                            }
                        }
                    }
                }
                (0 as i32);
                break '__lbl_ipa_insert_failed;
            }
            (*(entry)).id = id;
            (*(proc_ctx)).proc_ctx_hdl = ((id) as u32);
            { let __lp = ((&raw mut (*(entry)).ref_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            return (0 as i32);
        } // label: ipa_insert_failed
        list_move((((&raw mut (*(offset)).link)) as *mut list_head), (((((((&raw mut (*(htbl)).head_free_offset_list)) as *mut list_head)).wrapping_offset(((*(offset)).bin) as isize))) as *mut list_head));
        (*(entry)).offset_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_hdr_proc_ctx_offset_entry);
        list_del((((&raw mut (*(entry)).link)) as *mut list_head));
        { let __lp = ((&raw mut (*(htbl)).proc_ctx_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    } // label: bad_len
    if add_ref_hdr {
        { let __lp = ((&raw mut (*(hdr_entry)).ref_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    }
    (*(entry)).cookie = (0 as u32);
    kmem_cache_free((*(ipa3_ctx)).hdr_proc_ctx_cache, ((entry) as *mut core::ffi::c_void));
    return ((1 as i32)).wrapping_neg();
    0 as i32
}

// source line 569
unsafe extern "C" fn __ipa_add_hdr(mut hdr: *mut ipa_hdr_add, mut user: bool, mut entry_out: *mut *mut ipa3_hdr_entry) -> i32 {
    let mut entry: *mut ipa3_hdr_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_hdr_entry);
    let mut entry_t: *mut ipa3_hdr_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_hdr_entry);
    let mut next: *mut ipa3_hdr_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_hdr_entry);
    let mut offset: *mut ipa_hdr_offset_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_hdr_offset_entry);
    let mut bin: u32 = 0 as u32;
    let mut htbl: *mut ipa3_hdr_tbl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_hdr_tbl);
    let mut id: i32 = 0 as i32;
    let mut mem_size: i32 = 0 as i32;
    let mut hdr_tbl_loc: u32 = 0 as u32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__4: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__5: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                offset = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_hdr_offset_entry);
                if (((((*(hdr)).hdr_len) as i32)) > ((255 as i32))) {
                    {
                        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"__ipa_add_hdr\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d bad param\n\0".as_ptr()) as *const u8), ((b"__ipa_add_hdr\0".as_ptr()) as *const u8), (581 as i32)) };
}
 };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d bad param\n\0".as_ptr()) as *const u8), ((b"__ipa_add_hdr\0".as_ptr()) as *const u8), (581 as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d bad param\n\0".as_ptr()) as *const u8), ((b"__ipa_add_hdr\0".as_ptr()) as *const u8), (581 as i32));
                                }
                            }
                        }
                    }
                    __kforge_lbl = 7; continue '__kforge_sm;
                }
                if (!((((((*(hdr)).r#type) >= ((0 as u32)))) && ((((*(hdr)).r#type) < ((((4 as i32)) as u32))))))) {
                    {
                        { static mut _rs__1: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"__ipa_add_hdr\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d invalid hdr type %d\n\0".as_ptr()) as *const u8), ((b"__ipa_add_hdr\0".as_ptr()) as *const u8), (586 as i32), (*(hdr)).r#type) };
}
 };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d invalid hdr type %d\n\0".as_ptr()) as *const u8), ((b"__ipa_add_hdr\0".as_ptr()) as *const u8), (586 as i32), (*(hdr)).r#type);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d invalid hdr type %d\n\0".as_ptr()) as *const u8), ((b"__ipa_add_hdr\0".as_ptr()) as *const u8), (586 as i32), (*(hdr)).r#type);
                                }
                            }
                        }
                    }
                    __kforge_lbl = 7; continue '__kforge_sm;
                }
                entry = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = kmem_cache_alloc_noprof((*(ipa3_ctx)).hdr_cache, (3520 as u32));
    {
    }
} else {
    _res = kmem_cache_alloc_noprof((*(ipa3_ctx)).hdr_cache, (3520 as u32));
}
_res } }) as *mut ipa3_hdr_entry);
                if (!(!(entry).is_null())) {
                    __kforge_lbl = 7; continue '__kforge_sm;
                }
                INIT_LIST_HEAD((((&raw mut (*(entry)).link)) as *mut list_head));
                memcpy((((((&raw mut (*(entry)).hdr)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(hdr)).hdr)) as *mut u8)) as *const core::ffi::c_void), (((*(hdr)).hdr_len) as u64));
                (*(entry)).hdr_len = (((*(hdr)).hdr_len) as u32);
                sized_strscpy((((&raw mut (*(entry)).name)) as *mut u8), (((((&raw mut (*(hdr)).name)) as *mut u8)) as *const u8), (((32 as i32)) as u64));
                (*(entry)).is_partial = (*(hdr)).is_partial;
                (*(entry)).r#type = (*(hdr)).r#type;
                (*(entry)).is_eth2_ofst_valid = (*(hdr)).is_eth2_ofst_valid;
                (*(entry)).eth2_ofst = (*(hdr)).eth2_ofst;
                (*(entry)).cookie = (((1468208647 as i32)) as u32);
                (*(entry)).ipacm_installed = user;
                (*(entry)).is_lcl = ((if ((((((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).apps_hdr_size_ddr) != 0) && (((((((*(entry)).is_partial) as i32)) != 0) || ((((*(hdr)).status) == ((11738 as i32)))))))) || ((!(((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).apps_hdr_size) != 0)))) { (0 as i32) } else { (1 as i32) })) != 0;
                {
                    hdr_tbl_loc = (0 as u32);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = hdr_tbl_loc; let __nv = (__old).wrapping_add(1); hdr_tbl_loc = __nv; __old }; }
                        if !(((hdr_tbl_loc) < ((((2 as i32)) as u32)))) { break '__kf_loop_1; }
                        {
                            { { let __v: *mut ipa3_hdr_entry = { {
}
((((((((*((((&raw mut ((*((((&raw mut (*(ipa3_ctx)).hdr_tbl)) as *mut ipa3_hdr_tbl)).wrapping_offset((hdr_tbl_loc) as isize))).head_hdr_entry_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_hdr_entry) }; entry_t = __v; __v }; { let __v: *mut ipa3_hdr_entry = { {
}
(((((((((*(entry_t)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_hdr_entry) }; next = __v; __v } };
                            let mut __kf_first_2: bool = true;
                            '__kf_loop_2: loop {
                                if __kf_first_2 { __kf_first_2 = false; } else { { { let __v: *mut ipa3_hdr_entry = next; entry_t = __v; __v }; { let __v: *mut ipa3_hdr_entry = { {
}
(((((((((*(next)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_hdr_entry) }; next = __v; __v } }; }
                                if !((!((list_is_head((((((&raw mut (*(entry_t)).link)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((((&raw mut (*(ipa3_ctx)).hdr_tbl)) as *mut ipa3_hdr_tbl)).wrapping_offset((hdr_tbl_loc) as isize))).head_hdr_entry_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
                                if (((!((strcmp((((((&raw mut (*(entry_t)).name)) as *mut u8)) as *const u8), (((((&raw mut (*(entry)).name)) as *mut u8)) as *const u8))) != 0))) && (((((user) as i32)) == ((1 as i32))))) {
                                    {
                                        { static mut _rs__2: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__2))) as *mut ratelimit_state), ((b"__ipa_add_hdr\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d IPACM Trying to add hdr %s len=%d, duplicate entry, return old one\n\0".as_ptr()) as *const u8), ((b"__ipa_add_hdr\0".as_ptr()) as *const u8), (617 as i32), (((&raw mut (*(entry)).name)) as *mut u8), (*(entry)).hdr_len) };
}
 };
                                        if !(ipa3_ctx).is_null() {
                                            {
                                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d IPACM Trying to add hdr %s len=%d, duplicate entry, return old one\n\0".as_ptr()) as *const u8), ((b"__ipa_add_hdr\0".as_ptr()) as *const u8), (617 as i32), (((&raw mut (*(entry)).name)) as *mut u8), (*(entry)).hdr_len);
                                                }
                                            }
                                            {
                                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d IPACM Trying to add hdr %s len=%d, duplicate entry, return old one\n\0".as_ptr()) as *const u8), ((b"__ipa_add_hdr\0".as_ptr()) as *const u8), (617 as i32), (((&raw mut (*(entry)).name)) as *mut u8), (*(entry)).hdr_len);
                                                }
                                            }
                                        }
                                    }
                                    if !(entry_out).is_null() {
                                        (*(entry_out)) = entry_t;
                                    }
                                    kmem_cache_free((*(ipa3_ctx)).hdr_cache, ((entry) as *mut core::ffi::c_void));
                                    return (0 as i32);
                                }
                            }
                        }
                    }
                }
                if (((((*(hdr)).hdr_len) as u32)) <= ((*((((&raw const (ipa_hdr_bin_sz))) as *const u32)).wrapping_offset(((0 as i32)) as isize)))) {
                    bin = (0 as u32);
                } else {
                    if (((((*(hdr)).hdr_len) as u32)) <= ((*((((&raw const (ipa_hdr_bin_sz))) as *const u32)).wrapping_offset(((1 as i32)) as isize)))) {
                        bin = (((1 as i32)) as u32);
                    } else {
                        if (((((*(hdr)).hdr_len) as u32)) <= ((*((((&raw const (ipa_hdr_bin_sz))) as *const u32)).wrapping_offset(((2 as i32)) as isize)))) {
                            bin = (((2 as i32)) as u32);
                        } else {
                            if (((((*(hdr)).hdr_len) as u32)) <= ((*((((&raw const (ipa_hdr_bin_sz))) as *const u32)).wrapping_offset(((3 as i32)) as isize)))) {
                                bin = (((3 as i32)) as u32);
                            } else {
                                if (((((*(hdr)).hdr_len) as u32)) <= ((*((((&raw const (ipa_hdr_bin_sz))) as *const u32)).wrapping_offset(((4 as i32)) as isize)))) {
                                    bin = (((4 as i32)) as u32);
                                } else {
                                    if (((((((*(hdr)).hdr_len) as u32)) <= ((*((((&raw const (ipa_hdr_bin_sz))) as *const u32)).wrapping_offset(((5 as i32)) as isize))))) && ((((*(ipa3_ctx)).ipa_hw_type) >= ((((17 as i32)) as u32))))) {
                                        bin = (((5 as i32)) as u32);
                                    } else {
                                        {
                                            { static mut _rs__3: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__3))) as *mut ratelimit_state), ((b"__ipa_add_hdr\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d unexpected hdr len %d\n\0".as_ptr()) as *const u8), ((b"__ipa_add_hdr\0".as_ptr()) as *const u8), (644 as i32), (((*(hdr)).hdr_len) as i32)) };
}
 };
                                            if !(ipa3_ctx).is_null() {
                                                {
                                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d unexpected hdr len %d\n\0".as_ptr()) as *const u8), ((b"__ipa_add_hdr\0".as_ptr()) as *const u8), (644 as i32), (((*(hdr)).hdr_len) as i32));
                                                    }
                                                }
                                                {
                                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d unexpected hdr len %d\n\0".as_ptr()) as *const u8), ((b"__ipa_add_hdr\0".as_ptr()) as *const u8), (644 as i32), (((*(hdr)).hdr_len) as i32));
                                                    }
                                                }
                                            }
                                        }
                                        __kforge_lbl = 6; continue '__kforge_sm;
                                    }
                                }
                            }
                        }
                    }
                }
                htbl = (if ((((*(entry)).is_lcl) as i32)) != 0 { (((((((&raw mut (*(ipa3_ctx)).hdr_tbl)) as *mut ipa3_hdr_tbl)).wrapping_offset(((0 as i32)) as isize))) as *mut ipa3_hdr_tbl) } else { (((((((&raw mut (*(ipa3_ctx)).hdr_tbl)) as *mut ipa3_hdr_tbl)).wrapping_offset(((1 as i32)) as isize))) as *mut ipa3_hdr_tbl) });
                mem_size = (((if ((((*(entry)).is_lcl) as i32)) != 0 { (*((*((*(ipa3_ctx)).ctrl)).mem_partition)).apps_hdr_size } else { (*((*((*(ipa3_ctx)).ctrl)).mem_partition)).apps_hdr_size_ddr })) as i32);
                if (!((list_empty((((((((((&raw mut (*(htbl)).head_free_offset_list)) as *mut list_head)).wrapping_offset((bin) as isize))) as *mut list_head)) as *const list_head))) != 0)) {
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                '__kf_loop_3: while (((((*(htbl)).end).wrapping_add((*((((&raw const (ipa_hdr_bin_sz))) as *const u32)).wrapping_offset((bin) as isize))))) > (((mem_size) as u32))) {
                    if (*(entry)).is_lcl {
                        {
                            (0 as i32);
                            if !(ipa3_ctx).is_null() {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d SRAM header table was full allocting DDR header table! Requested: %d Left: %d name %s, end %d\n\0".as_ptr()) as *const u8), ((b"__ipa_add_hdr\0".as_ptr()) as *const u8), (663 as i32), (*((((&raw const (ipa_hdr_bin_sz))) as *const u32)).wrapping_offset((bin) as isize)), ((((mem_size) as u32)).wrapping_sub((*(htbl)).end)), (((&raw mut (*(entry)).name)) as *mut u8), (*(htbl)).end);
                                }
                            }
                        }
                        htbl = (((((((&raw mut (*(ipa3_ctx)).hdr_tbl)) as *mut ipa3_hdr_tbl)).wrapping_offset(((1 as i32)) as isize))) as *mut ipa3_hdr_tbl);
                        mem_size = (((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).apps_hdr_size_ddr) as i32);
                        (*(entry)).is_lcl = ((0 as i32)) != 0;
                    }
                    if (list_empty((((((((((&raw mut (*(htbl)).head_free_offset_list)) as *mut list_head)).wrapping_offset((bin) as isize))) as *mut list_head)) as *const list_head))) != 0 {
                        if (((!((*(entry)).is_lcl))) && ((((((*(htbl)).end).wrapping_add((*((((&raw const (ipa_hdr_bin_sz))) as *const u32)).wrapping_offset((bin) as isize))))) > (((mem_size) as u32))))) {
                            {
                                { {
}
_printk(((b"\x013ipa %s:%d No space in DDR header buffer! Requested: %d Left: %d name %s, end %d\n\0".as_ptr()) as *const u8), ((b"__ipa_add_hdr\0".as_ptr()) as *const u8), (673 as i32), (*((((&raw const (ipa_hdr_bin_sz))) as *const u32)).wrapping_offset((bin) as isize)), ((((mem_size) as u32)).wrapping_sub((*(htbl)).end)), (((&raw mut (*(entry)).name)) as *mut u8), (*(htbl)).end) };
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d No space in DDR header buffer! Requested: %d Left: %d name %s, end %d\n\0".as_ptr()) as *const u8), ((b"__ipa_add_hdr\0".as_ptr()) as *const u8), (673 as i32), (*((((&raw const (ipa_hdr_bin_sz))) as *const u32)).wrapping_offset((bin) as isize)), ((((mem_size) as u32)).wrapping_sub((*(htbl)).end)), (((&raw mut (*(entry)).name)) as *mut u8), (*(htbl)).end);
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d No space in DDR header buffer! Requested: %d Left: %d name %s, end %d\n\0".as_ptr()) as *const u8), ((b"__ipa_add_hdr\0".as_ptr()) as *const u8), (673 as i32), (*((((&raw const (ipa_hdr_bin_sz))) as *const u32)).wrapping_offset((bin) as isize)), ((((mem_size) as u32)).wrapping_sub((*(htbl)).end)), (((&raw mut (*(entry)).name)) as *mut u8), (*(htbl)).end);
                                        }
                                    }
                                }
                            }
                            __kforge_lbl = 6; continue '__kforge_sm;
                        }
                        {
                            (0 as i32);
                            if !(ipa3_ctx).is_null() {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d No free offset in DDR allocating new offset Requested: %d Left: %d name %s, end %d\n\0".as_ptr()) as *const u8), ((b"__ipa_add_hdr\0".as_ptr()) as *const u8), (678 as i32), (*((((&raw const (ipa_hdr_bin_sz))) as *const u32)).wrapping_offset((bin) as isize)), ((((mem_size) as u32)).wrapping_sub((*(htbl)).end)), (((&raw mut (*(entry)).name)) as *mut u8), (*(htbl)).end);
                                }
                            }
                        }
                        __kforge_lbl = 1; continue '__kforge_sm;
                    } else {
                        offset = { {
}
((((((((*((((((((&raw mut (*(htbl)).head_free_offset_list)) as *mut list_head)).wrapping_offset((bin) as isize))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa_hdr_offset_entry) };
                        list_move((((&raw mut (*(offset)).link)) as *mut list_head), (((((((&raw mut (*(htbl)).head_offset_list)) as *mut list_head)).wrapping_offset((bin) as isize))) as *mut list_head));
                        (*(entry)).offset_entry = offset;
                        (*(offset)).ipacm_installed = user;
                        __kforge_lbl = 4; continue '__kforge_sm;
                    }
                }
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: create_entry
            1 => {
                offset = (({ { let mut _res__4: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__5: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__4 = kmem_cache_alloc_noprof((*(ipa3_ctx)).hdr_offset_cache, (3520 as u32));
    {
    }
} else {
    _res__4 = kmem_cache_alloc_noprof((*(ipa3_ctx)).hdr_offset_cache, (3520 as u32));
}
_res__4 } }) as *mut ipa_hdr_offset_entry);
                if (!(!(offset).is_null())) {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d failed to alloc hdr offset object\n\0".as_ptr()) as *const u8), ((b"__ipa_add_hdr\0".as_ptr()) as *const u8), (694 as i32)) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to alloc hdr offset object\n\0".as_ptr()) as *const u8), ((b"__ipa_add_hdr\0".as_ptr()) as *const u8), (694 as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to alloc hdr offset object\n\0".as_ptr()) as *const u8), ((b"__ipa_add_hdr\0".as_ptr()) as *const u8), (694 as i32));
                                }
                            }
                        }
                    }
                    __kforge_lbl = 6; continue '__kforge_sm;
                }
                INIT_LIST_HEAD((((&raw mut (*(offset)).link)) as *mut list_head));
                (*(offset)).offset = (*(htbl)).end;
                (*(offset)).bin = bin;
                { let __lp = ((&raw mut (*(htbl)).end)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw const (ipa_hdr_bin_sz))) as *const u32)).wrapping_offset((bin) as isize))); *__lp = __nv; __nv };
                list_add((((&raw mut (*(offset)).link)) as *mut list_head), (((((((&raw mut (*(htbl)).head_offset_list)) as *mut list_head)).wrapping_offset((bin) as isize))) as *mut list_head));
                (*(entry)).offset_entry = offset;
                (*(offset)).ipacm_installed = user;
                __kforge_lbl = 3; continue '__kforge_sm;
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: __kf_if_else_0
            2 => {
                {
                    offset = { {
}
((((((((*((((((((&raw mut (*(htbl)).head_free_offset_list)) as *mut list_head)).wrapping_offset((bin) as isize))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa_hdr_offset_entry) };
                    list_move((((&raw mut (*(offset)).link)) as *mut list_head), (((((((&raw mut (*(htbl)).head_offset_list)) as *mut list_head)).wrapping_offset((bin) as isize))) as *mut list_head));
                    (*(entry)).offset_entry = offset;
                    (*(offset)).ipacm_installed = user;
                }
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: __kf_if_end_0
            3 => {
                __kforge_lbl = 4;
                continue '__kforge_sm;
            }
            // label: free_list
            4 => {
                list_add((((&raw mut (*(entry)).link)) as *mut list_head), (((&raw mut (*(htbl)).head_hdr_entry_list)) as *mut list_head));
                { let __lp = ((&raw mut (*(htbl)).hdr_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                {
                    (0 as i32);
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d add hdr of sz=%d hdr_cnt=%d ofst=%d to %s table\n\0".as_ptr()) as *const u8), ((b"__ipa_add_hdr\0".as_ptr()) as *const u8), (726 as i32), (((*(hdr)).hdr_len) as i32), (*(htbl)).hdr_cnt, (*((*(entry)).offset_entry)).offset, (if ((((*(entry)).is_lcl) as i32)) != 0 { ((b"SRAM\0".as_ptr()) as *mut u8) } else { ((b"DDR\0".as_ptr()) as *mut u8) }));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d add hdr of sz=%d hdr_cnt=%d ofst=%d to %s table\n\0".as_ptr()) as *const u8), ((b"__ipa_add_hdr\0".as_ptr()) as *const u8), (726 as i32), (((*(hdr)).hdr_len) as i32), (*(htbl)).hdr_cnt, (*((*(entry)).offset_entry)).offset, (if ((((*(entry)).is_lcl) as i32)) != 0 { ((b"SRAM\0".as_ptr()) as *mut u8) } else { ((b"DDR\0".as_ptr()) as *mut u8) }));
                            }
                        }
                    }
                }
                id = ipa3_id_alloc(((entry) as *mut core::ffi::c_void));
                if ((id) < ((0 as i32))) {
                    {
                        { static mut _rs__6: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__6))) as *mut ratelimit_state), ((b"__ipa_add_hdr\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d failed to alloc id\n\0".as_ptr()) as *const u8), ((b"__ipa_add_hdr\0".as_ptr()) as *const u8), (730 as i32)) };
}
 };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to alloc id\n\0".as_ptr()) as *const u8), ((b"__ipa_add_hdr\0".as_ptr()) as *const u8), (730 as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to alloc id\n\0".as_ptr()) as *const u8), ((b"__ipa_add_hdr\0".as_ptr()) as *const u8), (730 as i32));
                                }
                            }
                        }
                    }
                    (0 as i32);
                    __kforge_lbl = 5; continue '__kforge_sm;
                }
                (*(entry)).id = id;
                (*(hdr)).hdr_hdl = ((id) as u32);
                { let __lp = ((&raw mut (*(entry)).ref_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                if !(entry_out).is_null() {
                    (*(entry_out)) = entry;
                }
                return (0 as i32);
                __kforge_lbl = 5;
                continue '__kforge_sm;
            }
            // label: ipa_insert_failed
            5 => {
                if !(offset).is_null() {
                    list_move((((&raw mut (*(offset)).link)) as *mut list_head), (((((((&raw mut (*(htbl)).head_free_offset_list)) as *mut list_head)).wrapping_offset(((*(offset)).bin) as isize))) as *mut list_head));
                }
                (*(entry)).offset_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_hdr_offset_entry);
                { let __lp = ((&raw mut (*(htbl)).hdr_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                list_del((((&raw mut (*(entry)).link)) as *mut list_head));
                __kforge_lbl = 6;
                continue '__kforge_sm;
            }
            // label: bad_hdr_len
            6 => {
                (*(entry)).cookie = (0 as u32);
                kmem_cache_free((*(ipa3_ctx)).hdr_cache, ((entry) as *mut core::ffi::c_void));
                __kforge_lbl = 7;
                continue '__kforge_sm;
            }
            // label: error
            7 => {
                return ((1 as i32)).wrapping_neg();
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 757
unsafe extern "C" fn __ipa3_del_hdr_proc_ctx(mut proc_ctx_hdl: u32, mut release_hdr: bool, mut by_user: bool) -> i32 {
    let mut entry: *mut ipa3_hdr_proc_ctx_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_hdr_proc_ctx_entry);
    let mut htbl: *mut ipa3_hdr_proc_ctx_tbl = (((&raw mut (*(ipa3_ctx)).hdr_proc_ctx_tbl)) as *mut ipa3_hdr_proc_ctx_tbl);
    entry = ((ipa3_id_find(proc_ctx_hdl)) as *mut ipa3_hdr_proc_ctx_entry);
    if (((!(!(entry).is_null()))) || ((((*(entry)).cookie) != ((((1468208648 as i32)) as u32))))) {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"__ipa3_del_hdr_proc_ctx\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d bad param\n\0".as_ptr()) as *const u8), ((b"__ipa3_del_hdr_proc_ctx\0".as_ptr()) as *const u8), (765 as i32)) };
}
 };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d bad param\n\0".as_ptr()) as *const u8), ((b"__ipa3_del_hdr_proc_ctx\0".as_ptr()) as *const u8), (765 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d bad param\n\0".as_ptr()) as *const u8), ((b"__ipa3_del_hdr_proc_ctx\0".as_ptr()) as *const u8), (765 as i32));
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
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d del proc ctx cnt=%d ofst=%d\n\0".as_ptr()) as *const u8), ((b"__ipa3_del_hdr_proc_ctx\0".as_ptr()) as *const u8), (770 as i32), (*(htbl)).proc_ctx_cnt, (*((*(entry)).offset_entry)).offset);
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d del proc ctx cnt=%d ofst=%d\n\0".as_ptr()) as *const u8), ((b"__ipa3_del_hdr_proc_ctx\0".as_ptr()) as *const u8), (770 as i32), (*(htbl)).proc_ctx_cnt, (*((*(entry)).offset_entry)).offset);
                }
            }
        }
    }
    if (((((by_user) as i32)) != 0) && (((((*(entry)).user_deleted) as i32)) != 0)) {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"__ipa3_del_hdr_proc_ctx\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d proc_ctx already deleted by user\n\0".as_ptr()) as *const u8), ((b"__ipa3_del_hdr_proc_ctx\0".as_ptr()) as *const u8), (773 as i32)) };
}
 };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d proc_ctx already deleted by user\n\0".as_ptr()) as *const u8), ((b"__ipa3_del_hdr_proc_ctx\0".as_ptr()) as *const u8), (773 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d proc_ctx already deleted by user\n\0".as_ptr()) as *const u8), ((b"__ipa3_del_hdr_proc_ctx\0".as_ptr()) as *const u8), (773 as i32));
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if by_user {
        (*(entry)).user_deleted = ((1 as i32)) != 0;
    }
    if ({ let __lp = ((&raw mut (*(entry)).ref_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __nv }) != 0 {
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d proc_ctx_hdl %x ref_cnt %d\n\0".as_ptr()) as *const u8), ((b"__ipa3_del_hdr_proc_ctx\0".as_ptr()) as *const u8), (782 as i32), proc_ctx_hdl, (*(entry)).ref_cnt);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d proc_ctx_hdl %x ref_cnt %d\n\0".as_ptr()) as *const u8), ((b"__ipa3_del_hdr_proc_ctx\0".as_ptr()) as *const u8), (782 as i32), proc_ctx_hdl, (*(entry)).ref_cnt);
                    }
                }
            }
        }
        return (0 as i32);
    }
    if ((!((*(entry)).hdr).is_null()) && (((entry) == ((*((*(entry)).hdr)).proc_ctx)))) {
        (*((*(entry)).hdr)).proc_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_hdr_proc_ctx_entry);
    }
    if ((!((*(entry)).hdr).is_null()) && ((((release_hdr) as i32)) != 0)) {
        __ipa3_del_hdr((((*((*(entry)).hdr)).id) as u32), ((0 as i32)) != 0);
    }
    list_move((((&raw mut (*((*(entry)).offset_entry)).link)) as *mut list_head), (((((((&raw mut (*(htbl)).head_free_offset_list)) as *mut list_head)).wrapping_offset(((*((*(entry)).offset_entry)).bin) as isize))) as *mut list_head));
    list_del((((&raw mut (*(entry)).link)) as *mut list_head));
    { let __lp = ((&raw mut (*(htbl)).proc_ctx_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    (*(entry)).cookie = (0 as u32);
    kmem_cache_free((*(ipa3_ctx)).hdr_proc_ctx_cache, ((entry) as *mut core::ffi::c_void));
    ipa3_id_remove(proc_ctx_hdl);
    return (0 as i32);
}

// source line 805
unsafe extern "C" fn __ipa_add_hpc_hdr_insertion(mut hdr: *mut ipa_hdr_add, mut user: bool) -> i32 {
    let mut entry: *mut ipa3_hdr_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_hdr_entry);
    let mut proc_ctx: ipa_hdr_proc_ctx_add = core::mem::zeroed::<ipa_hdr_proc_ctx_add>();
    '__lbl_error: {
        '__lbl_fail_add_proc_ctx: {
            entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_hdr_entry);
            (*(hdr)).status = (11738 as i32);
            if (__ipa_add_hdr(hdr, user, (((&raw mut (entry))) as *mut *mut ipa3_hdr_entry))) != 0 {
                break '__lbl_error;
            }
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d adding processing context for header %s\n\0".as_ptr()) as *const u8), ((b"__ipa_add_hpc_hdr_insertion\0".as_ptr()) as *const u8), (815 as i32), (((&raw mut (*(hdr)).name)) as *mut u8));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d adding processing context for header %s\n\0".as_ptr()) as *const u8), ((b"__ipa_add_hpc_hdr_insertion\0".as_ptr()) as *const u8), (815 as i32), (((&raw mut (*(hdr)).name)) as *mut u8));
                        }
                    }
                }
            }
            (proc_ctx).r#type = (0 as u32);
            (proc_ctx).hdr_hdl = (*(hdr)).hdr_hdl;
            if (__ipa_add_hdr_proc_ctx((((&raw mut (proc_ctx))) as *mut ipa_hdr_proc_ctx_add), ((1 as i32)) != 0, user)) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d failed to add hdr proc ctx\n\0".as_ptr()) as *const u8), ((b"__ipa_add_hpc_hdr_insertion\0".as_ptr()) as *const u8), (819 as i32)) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to add hdr proc ctx\n\0".as_ptr()) as *const u8), ((b"__ipa_add_hpc_hdr_insertion\0".as_ptr()) as *const u8), (819 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to add hdr proc ctx\n\0".as_ptr()) as *const u8), ((b"__ipa_add_hpc_hdr_insertion\0".as_ptr()) as *const u8), (819 as i32));
                            }
                        }
                    }
                }
                break '__lbl_fail_add_proc_ctx;
            }
            (*(entry)).proc_ctx = ((ipa3_id_find((proc_ctx).proc_ctx_hdl)) as *mut ipa3_hdr_proc_ctx_entry);
            (0 as i32);
            { let __lp = ((&raw mut (*((*(entry)).proc_ctx)).ref_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            return (0 as i32);
        } // label: fail_add_proc_ctx
        __ipa3_del_hdr((*(hdr)).hdr_hdl, user);
    } // label: error
    return ((1 as i32)).wrapping_neg();
    0 as i32
}

// source line 834
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __ipa3_del_hdr(mut hdr_hdl: u32, mut by_user: bool) -> i32 {
    let mut entry: *mut ipa3_hdr_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_hdr_entry);
    let mut htbl: *mut ipa3_hdr_tbl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_hdr_tbl);
    entry = ((ipa3_id_find(hdr_hdl)) as *mut ipa3_hdr_entry);
    if ((entry) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_hdr_entry))) {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"__ipa3_del_hdr\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d lookup failed\n\0".as_ptr()) as *const u8), ((b"__ipa3_del_hdr\0".as_ptr()) as *const u8), (841 as i32)) };
}
 };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d lookup failed\n\0".as_ptr()) as *const u8), ((b"__ipa3_del_hdr\0".as_ptr()) as *const u8), (841 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d lookup failed\n\0".as_ptr()) as *const u8), ((b"__ipa3_del_hdr\0".as_ptr()) as *const u8), (841 as i32));
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(entry)).cookie) != ((((1468208647 as i32)) as u32))) {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"__ipa3_del_hdr\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d bad parm\n\0".as_ptr()) as *const u8), ((b"__ipa3_del_hdr\0".as_ptr()) as *const u8), (846 as i32)) };
}
 };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d bad parm\n\0".as_ptr()) as *const u8), ((b"__ipa3_del_hdr\0".as_ptr()) as *const u8), (846 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d bad parm\n\0".as_ptr()) as *const u8), ((b"__ipa3_del_hdr\0".as_ptr()) as *const u8), (846 as i32));
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    htbl = (if ((((*(entry)).is_lcl) as i32)) != 0 { (((((((&raw mut (*(ipa3_ctx)).hdr_tbl)) as *mut ipa3_hdr_tbl)).wrapping_offset(((0 as i32)) as isize))) as *mut ipa3_hdr_tbl) } else { (((((((&raw mut (*(ipa3_ctx)).hdr_tbl)) as *mut ipa3_hdr_tbl)).wrapping_offset(((1 as i32)) as isize))) as *mut ipa3_hdr_tbl) });
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d del hdr of len=%d hdr_cnt=%d ofst=%d\n\0".as_ptr()) as *const u8), ((b"__ipa3_del_hdr\0".as_ptr()) as *const u8), (853 as i32), (*(entry)).hdr_len, (*(htbl)).hdr_cnt, (*((*(entry)).offset_entry)).offset);
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d del hdr of len=%d hdr_cnt=%d ofst=%d\n\0".as_ptr()) as *const u8), ((b"__ipa3_del_hdr\0".as_ptr()) as *const u8), (853 as i32), (*(entry)).hdr_len, (*(htbl)).hdr_cnt, (*((*(entry)).offset_entry)).offset);
                }
            }
        }
    }
    if (((((by_user) as i32)) != 0) && (((((*(entry)).user_deleted) as i32)) != 0)) {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"__ipa3_del_hdr\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d proc_ctx already deleted by user\n\0".as_ptr()) as *const u8), ((b"__ipa3_del_hdr\0".as_ptr()) as *const u8), (856 as i32)) };
}
 };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d proc_ctx already deleted by user\n\0".as_ptr()) as *const u8), ((b"__ipa3_del_hdr\0".as_ptr()) as *const u8), (856 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d proc_ctx already deleted by user\n\0".as_ptr()) as *const u8), ((b"__ipa3_del_hdr\0".as_ptr()) as *const u8), (856 as i32));
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if by_user {
        if (!((strcmp((((((&raw mut (*(entry)).name)) as *mut u8)) as *const u8), ((b"ipa_lan_hdr\0".as_ptr()) as *const u8))) != 0)) {
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Trying to delete hdr %s offset=%u\n\0".as_ptr()) as *const u8), ((b"__ipa3_del_hdr\0".as_ptr()) as *const u8), (863 as i32), (((&raw mut (*(entry)).name)) as *mut u8), (*((*(entry)).offset_entry)).offset);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Trying to delete hdr %s offset=%u\n\0".as_ptr()) as *const u8), ((b"__ipa3_del_hdr\0".as_ptr()) as *const u8), (863 as i32), (((&raw mut (*(entry)).name)) as *mut u8), (*((*(entry)).offset_entry)).offset);
                        }
                    }
                }
            }
            if (!(((*((*(entry)).offset_entry)).offset) != 0)) {
                {
                    { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"__ipa3_del_hdr\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d User cannot delete default header\n\0".as_ptr()) as *const u8), ((b"__ipa3_del_hdr\0".as_ptr()) as *const u8), (866 as i32)) };
}
 };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d User cannot delete default header\n\0".as_ptr()) as *const u8), ((b"__ipa3_del_hdr\0".as_ptr()) as *const u8), (866 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d User cannot delete default header\n\0".as_ptr()) as *const u8), ((b"__ipa3_del_hdr\0".as_ptr()) as *const u8), (866 as i32));
                            }
                        }
                    }
                }
                return ((1 as i32)).wrapping_neg();
            }
        }
        (*(entry)).user_deleted = ((1 as i32)) != 0;
    }
    if ({ let __lp = ((&raw mut (*(entry)).ref_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __nv }) != 0 {
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d hdr_hdl %x ref_cnt %d\n\0".as_ptr()) as *const u8), ((b"__ipa3_del_hdr\0".as_ptr()) as *const u8), (874 as i32), hdr_hdl, (*(entry)).ref_cnt);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d hdr_hdl %x ref_cnt %d\n\0".as_ptr()) as *const u8), ((b"__ipa3_del_hdr\0".as_ptr()) as *const u8), (874 as i32), hdr_hdl, (*(entry)).ref_cnt);
                    }
                }
            }
        }
        return (0 as i32);
    }
    if ((!((*(entry)).proc_ctx).is_null()) && (((entry) == ((*((*(entry)).proc_ctx)).hdr)))) {
        (*((*(entry)).proc_ctx)).hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_hdr_entry);
    }
    if !((*(entry)).proc_ctx).is_null() {
        __ipa3_del_hdr_proc_ctx((((*((*(entry)).proc_ctx)).id) as u32), ((0 as i32)) != 0, ((0 as i32)) != 0);
    }
    list_move((((&raw mut (*((*(entry)).offset_entry)).link)) as *mut list_head), (((((((&raw mut (*(htbl)).head_free_offset_list)) as *mut list_head)).wrapping_offset(((*((*(entry)).offset_entry)).bin) as isize))) as *mut list_head));
    list_del((((&raw mut (*(entry)).link)) as *mut list_head));
    { let __lp = ((&raw mut (*(htbl)).hdr_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    (*(entry)).cookie = (0 as u32);
    kmem_cache_free((*(ipa3_ctx)).hdr_cache, ((entry) as *mut core::ffi::c_void));
    ipa3_id_remove(hdr_hdl);
    return (0 as i32);
}

// source line 908
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_add_hdr_hpc(mut hdrs: *mut ipa_ioc_add_hdr) -> i32 {
    return ipa3_add_hdr_hpc_usr(hdrs, ((0 as i32)) != 0);
}

// source line 924
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_add_hdr_hpc_usr(mut hdrs: *mut ipa_ioc_add_hdr, mut user_only: bool) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut result: i32 = 0 as i32;
    '__lbl_bail: {
        result = ((14 as i32)).wrapping_neg();
        if ((((hdrs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ioc_add_hdr)))) || ((((((*(hdrs)).num_hdrs) as i32)) == ((0 as i32))))) {
            {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_add_hdr_hpc_usr\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d bad parm\n\0".as_ptr()) as *const u8), ((b"ipa3_add_hdr_hpc_usr\0".as_ptr()) as *const u8), (930 as i32)) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d bad parm\n\0".as_ptr()) as *const u8), ((b"ipa3_add_hdr_hpc_usr\0".as_ptr()) as *const u8), (930 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d bad parm\n\0".as_ptr()) as *const u8), ((b"ipa3_add_hdr_hpc_usr\0".as_ptr()) as *const u8), (930 as i32));
                        }
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d adding %d headers to IPA driver internal data struct\n\0".as_ptr()) as *const u8), ((b"ipa3_add_hdr_hpc_usr\0".as_ptr()) as *const u8), (936 as i32), (((*(hdrs)).num_hdrs) as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d adding %d headers to IPA driver internal data struct\n\0".as_ptr()) as *const u8), ((b"ipa3_add_hdr_hpc_usr\0".as_ptr()) as *const u8), (936 as i32), (((*(hdrs)).num_hdrs) as i32));
                    }
                }
            }
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((*(hdrs)).num_hdrs) as i32)))) { break '__kf_loop_1; }
                if (__ipa_add_hpc_hdr_insertion((((((((&raw mut (*(hdrs)).hdr)) as *mut ipa_hdr_add)).wrapping_offset((i) as isize))) as *mut ipa_hdr_add), user_only)) != 0 {
                    {
                        { static mut _rs__1: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"ipa3_add_hdr_hpc_usr\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d failed to add hdr hpc %d\n\0".as_ptr()) as *const u8), ((b"ipa3_add_hdr_hpc_usr\0".as_ptr()) as *const u8), (939 as i32), i) };
}
 };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to add hdr hpc %d\n\0".as_ptr()) as *const u8), ((b"ipa3_add_hdr_hpc_usr\0".as_ptr()) as *const u8), (939 as i32), i);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to add hdr hpc %d\n\0".as_ptr()) as *const u8), ((b"ipa3_add_hdr_hpc_usr\0".as_ptr()) as *const u8), (939 as i32), i);
                                }
                            }
                        }
                    }
                    ((*((((&raw mut (*(hdrs)).hdr)) as *mut ipa_hdr_add)).wrapping_offset((i) as isize))).status = ((1 as i32)).wrapping_neg();
                } else {
                    ((*((((&raw mut (*(hdrs)).hdr)) as *mut ipa_hdr_add)).wrapping_offset((i) as isize))).status = (0 as i32);
                }
            }
        }
        if ((*(hdrs)).commit) != 0 {
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d committing all headers to IPA core\0".as_ptr()) as *const u8), ((b"ipa3_add_hdr_hpc_usr\0".as_ptr()) as *const u8), (948 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d committing all headers to IPA core\0".as_ptr()) as *const u8), ((b"ipa3_add_hdr_hpc_usr\0".as_ptr()) as *const u8), (948 as i32));
                        }
                    }
                }
            }
            if ((((*((*(ipa3_ctx)).ctrl)).ipa3_commit_hdr).unwrap_unchecked())()) != 0 {
                result = ((1 as i32)).wrapping_neg();
                break '__lbl_bail;
            }
        }
        result = (0 as i32);
    } // label: bail
    mutex_unlock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
    return result;
    0 as i32
}

// source line 970
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_del_hdr_hpc_usr(mut hdls: *mut ipa_ioc_del_hdr, mut by_user: bool) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut result: i32 = 0 as i32;
    let mut entry: *mut ipa3_hdr_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_hdr_entry);
    let mut proc_ctx_entry: *mut ipa3_hdr_proc_ctx_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_hdr_proc_ctx_entry);
    '__lbl_bail: {
        result = (0 as i32);
        if ((((hdls) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ioc_del_hdr)))) || ((((((*(hdls)).num_hdls) as i32)) == ((0 as i32))))) {
            {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_del_hdr_hpc_usr\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d bad parm\n\0".as_ptr()) as *const u8), ((b"ipa3_del_hdr_hpc_usr\0".as_ptr()) as *const u8), (978 as i32)) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d bad parm\n\0".as_ptr()) as *const u8), ((b"ipa3_del_hdr_hpc_usr\0".as_ptr()) as *const u8), (978 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d bad parm\n\0".as_ptr()) as *const u8), ((b"ipa3_del_hdr_hpc_usr\0".as_ptr()) as *const u8), (978 as i32));
                        }
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((*(hdls)).num_hdls) as i32)))) { break '__kf_loop_1; }
                entry = ((ipa3_id_find(((*((((&raw mut (*(hdls)).hdl)) as *mut ipa_hdr_del)).wrapping_offset((i) as isize))).hdl)) as *mut ipa3_hdr_entry);
                if !(entry).is_null() {
                    proc_ctx_entry = (*(entry)).proc_ctx;
                    (*(entry)).proc_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_hdr_proc_ctx_entry);
                    { let __lp = ((&raw mut (*(entry)).ref_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                    result = ((((__ipa3_del_hdr(((*((((&raw mut (*(hdls)).hdl)) as *mut ipa_hdr_del)).wrapping_offset((i) as isize))).hdl, by_user)) != ((0 as i32)))) as i32);
                    if !(proc_ctx_entry).is_null() {
                        { let __lp = ((&raw mut (*(proc_ctx_entry)).ref_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                        result = ((((__ipa3_del_hdr_proc_ctx((((*(proc_ctx_entry)).id) as u32), ((0 as i32)) != 0, ((0 as i32)) != 0)) != ((0 as i32)))) as i32);
                    }
                }
                ((*((((&raw mut (*(hdls)).hdl)) as *mut ipa_hdr_del)).wrapping_offset((i) as isize))).status = result;
            }
        }
        if ((*(hdls)).commit) != 0 {
            if ((((*((*(ipa3_ctx)).ctrl)).ipa3_commit_hdr).unwrap_unchecked())()) != 0 {
                result = ((1 as i32)).wrapping_neg();
                break '__lbl_bail;
            }
        }
        result = (0 as i32);
    } // label: bail
    mutex_unlock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
    return result;
    0 as i32
}

// source line 1022
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_del_hdr_hpc(mut hdrs: *mut ipa_ioc_del_hdr) -> i32 {
    return ipa3_del_hdr_hpc_usr(hdrs, ((0 as i32)) != 0);
}

// source line 1037
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_add_hdr(mut hdrs: *mut ipa_ioc_add_hdr) -> i32 {
    return ipa3_add_hdr_usr(hdrs, ((0 as i32)) != 0);
}

// source line 1053
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_add_hdr_usr(mut hdrs: *mut ipa_ioc_add_hdr, mut user_only: bool) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut result: i32 = 0 as i32;
    '__lbl_bail: {
        result = ((14 as i32)).wrapping_neg();
        if ((((hdrs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ioc_add_hdr)))) || ((((((*(hdrs)).num_hdrs) as i32)) == ((0 as i32))))) {
            {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_add_hdr_usr\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d bad parm\n\0".as_ptr()) as *const u8), ((b"ipa3_add_hdr_usr\0".as_ptr()) as *const u8), (1059 as i32)) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d bad parm\n\0".as_ptr()) as *const u8), ((b"ipa3_add_hdr_usr\0".as_ptr()) as *const u8), (1059 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d bad parm\n\0".as_ptr()) as *const u8), ((b"ipa3_add_hdr_usr\0".as_ptr()) as *const u8), (1059 as i32));
                        }
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d adding %d headers to IPA driver internal data struct\n\0".as_ptr()) as *const u8), ((b"ipa3_add_hdr_usr\0".as_ptr()) as *const u8), (1065 as i32), (((*(hdrs)).num_hdrs) as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d adding %d headers to IPA driver internal data struct\n\0".as_ptr()) as *const u8), ((b"ipa3_add_hdr_usr\0".as_ptr()) as *const u8), (1065 as i32), (((*(hdrs)).num_hdrs) as i32));
                    }
                }
            }
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((*(hdrs)).num_hdrs) as i32)))) { break '__kf_loop_1; }
                if (__ipa_add_hdr((((((((&raw mut (*(hdrs)).hdr)) as *mut ipa_hdr_add)).wrapping_offset((i) as isize))) as *mut ipa_hdr_add), user_only, (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut ipa3_hdr_entry))) != 0 {
                    {
                        { static mut _rs__1: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"ipa3_add_hdr_usr\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d failed to add hdr %d\n\0".as_ptr()) as *const u8), ((b"ipa3_add_hdr_usr\0".as_ptr()) as *const u8), (1068 as i32), i) };
}
 };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to add hdr %d\n\0".as_ptr()) as *const u8), ((b"ipa3_add_hdr_usr\0".as_ptr()) as *const u8), (1068 as i32), i);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to add hdr %d\n\0".as_ptr()) as *const u8), ((b"ipa3_add_hdr_usr\0".as_ptr()) as *const u8), (1068 as i32), i);
                                }
                            }
                        }
                    }
                    ((*((((&raw mut (*(hdrs)).hdr)) as *mut ipa_hdr_add)).wrapping_offset((i) as isize))).status = ((1 as i32)).wrapping_neg();
                } else {
                    ((*((((&raw mut (*(hdrs)).hdr)) as *mut ipa_hdr_add)).wrapping_offset((i) as isize))).status = (0 as i32);
                }
            }
        }
        if ((*(hdrs)).commit) != 0 {
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d committing all headers to IPA core\0".as_ptr()) as *const u8), ((b"ipa3_add_hdr_usr\0".as_ptr()) as *const u8), (1076 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d committing all headers to IPA core\0".as_ptr()) as *const u8), ((b"ipa3_add_hdr_usr\0".as_ptr()) as *const u8), (1076 as i32));
                        }
                    }
                }
            }
            if ((((*((*(ipa3_ctx)).ctrl)).ipa3_commit_hdr).unwrap_unchecked())()) != 0 {
                result = ((1 as i32)).wrapping_neg();
                break '__lbl_bail;
            }
        }
        result = (0 as i32);
    } // label: bail
    mutex_unlock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
    return result;
    0 as i32
}

// source line 1098
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_del_hdr_by_user(mut hdls: *mut ipa_ioc_del_hdr, mut by_user: bool) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut result: i32 = 0 as i32;
    '__lbl_bail: {
        result = ((14 as i32)).wrapping_neg();
        if ((((hdls) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ioc_del_hdr)))) || ((((((*(hdls)).num_hdls) as i32)) == ((0 as i32))))) {
            {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_del_hdr_by_user\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d bad parm\n\0".as_ptr()) as *const u8), ((b"ipa3_del_hdr_by_user\0".as_ptr()) as *const u8), (1104 as i32)) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d bad parm\n\0".as_ptr()) as *const u8), ((b"ipa3_del_hdr_by_user\0".as_ptr()) as *const u8), (1104 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d bad parm\n\0".as_ptr()) as *const u8), ((b"ipa3_del_hdr_by_user\0".as_ptr()) as *const u8), (1104 as i32));
                        }
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((*(hdls)).num_hdls) as i32)))) { break '__kf_loop_1; }
                if (__ipa3_del_hdr(((*((((&raw mut (*(hdls)).hdl)) as *mut ipa_hdr_del)).wrapping_offset((i) as isize))).hdl, by_user)) != 0 {
                    {
                        { static mut _rs__1: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"ipa3_del_hdr_by_user\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d failed to del hdr %i\n\0".as_ptr()) as *const u8), ((b"ipa3_del_hdr_by_user\0".as_ptr()) as *const u8), (1111 as i32), i) };
}
 };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to del hdr %i\n\0".as_ptr()) as *const u8), ((b"ipa3_del_hdr_by_user\0".as_ptr()) as *const u8), (1111 as i32), i);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to del hdr %i\n\0".as_ptr()) as *const u8), ((b"ipa3_del_hdr_by_user\0".as_ptr()) as *const u8), (1111 as i32), i);
                                }
                            }
                        }
                    }
                    ((*((((&raw mut (*(hdls)).hdl)) as *mut ipa_hdr_del)).wrapping_offset((i) as isize))).status = ((1 as i32)).wrapping_neg();
                } else {
                    ((*((((&raw mut (*(hdls)).hdl)) as *mut ipa_hdr_del)).wrapping_offset((i) as isize))).status = (0 as i32);
                }
            }
        }
        if ((*(hdls)).commit) != 0 {
            if ((((*((*(ipa3_ctx)).ctrl)).ipa3_commit_hdr).unwrap_unchecked())()) != 0 {
                result = ((1 as i32)).wrapping_neg();
                break '__lbl_bail;
            }
        }
        result = (0 as i32);
    } // label: bail
    mutex_unlock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
    return result;
    0 as i32
}

// source line 1139
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_del_hdr(mut hdls: *mut ipa_ioc_del_hdr) -> i32 {
    return ipa3_del_hdr_by_user(hdls, ((0 as i32)) != 0);
}

// source line 1155
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_add_hdr_proc_ctx(mut proc_ctxs: *mut ipa_ioc_add_hdr_proc_ctx, mut user_only: bool) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut result: i32 = 0 as i32;
    '__lbl_bail: {
        result = ((14 as i32)).wrapping_neg();
        if ((((proc_ctxs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ioc_add_hdr_proc_ctx)))) || ((((((*(proc_ctxs)).num_proc_ctxs) as i32)) == ((0 as i32))))) {
            {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_add_hdr_proc_ctx\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d bad parm\n\0".as_ptr()) as *const u8), ((b"ipa3_add_hdr_proc_ctx\0".as_ptr()) as *const u8), (1162 as i32)) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d bad parm\n\0".as_ptr()) as *const u8), ((b"ipa3_add_hdr_proc_ctx\0".as_ptr()) as *const u8), (1162 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d bad parm\n\0".as_ptr()) as *const u8), ((b"ipa3_add_hdr_proc_ctx\0".as_ptr()) as *const u8), (1162 as i32));
                        }
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d adding %d header processing contextes to IPA driver\n\0".as_ptr()) as *const u8), ((b"ipa3_add_hdr_proc_ctx\0".as_ptr()) as *const u8), (1168 as i32), (((*(proc_ctxs)).num_proc_ctxs) as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d adding %d header processing contextes to IPA driver\n\0".as_ptr()) as *const u8), ((b"ipa3_add_hdr_proc_ctx\0".as_ptr()) as *const u8), (1168 as i32), (((*(proc_ctxs)).num_proc_ctxs) as i32));
                    }
                }
            }
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((*(proc_ctxs)).num_proc_ctxs) as i32)))) { break '__kf_loop_1; }
                if (__ipa_add_hdr_proc_ctx((((((((&raw mut (*(proc_ctxs)).proc_ctx)) as *mut ipa_hdr_proc_ctx_add)).wrapping_offset((i) as isize))) as *mut ipa_hdr_proc_ctx_add), ((1 as i32)) != 0, user_only)) != 0 {
                    {
                        { static mut _rs__1: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"ipa3_add_hdr_proc_ctx\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d failed to add hdr proc ctx %d\n\0".as_ptr()) as *const u8), ((b"ipa3_add_hdr_proc_ctx\0".as_ptr()) as *const u8), (1172 as i32), i) };
}
 };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to add hdr proc ctx %d\n\0".as_ptr()) as *const u8), ((b"ipa3_add_hdr_proc_ctx\0".as_ptr()) as *const u8), (1172 as i32), i);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to add hdr proc ctx %d\n\0".as_ptr()) as *const u8), ((b"ipa3_add_hdr_proc_ctx\0".as_ptr()) as *const u8), (1172 as i32), i);
                                }
                            }
                        }
                    }
                    ((*((((&raw mut (*(proc_ctxs)).proc_ctx)) as *mut ipa_hdr_proc_ctx_add)).wrapping_offset((i) as isize))).status = ((1 as i32)).wrapping_neg();
                } else {
                    ((*((((&raw mut (*(proc_ctxs)).proc_ctx)) as *mut ipa_hdr_proc_ctx_add)).wrapping_offset((i) as isize))).status = (0 as i32);
                }
            }
        }
        if ((*(proc_ctxs)).commit) != 0 {
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d committing all headers to IPA core\0".as_ptr()) as *const u8), ((b"ipa3_add_hdr_proc_ctx\0".as_ptr()) as *const u8), (1180 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d committing all headers to IPA core\0".as_ptr()) as *const u8), ((b"ipa3_add_hdr_proc_ctx\0".as_ptr()) as *const u8), (1180 as i32));
                        }
                    }
                }
            }
            if ((((*((*(ipa3_ctx)).ctrl)).ipa3_commit_hdr).unwrap_unchecked())()) != 0 {
                result = ((1 as i32)).wrapping_neg();
                break '__lbl_bail;
            }
        }
        result = (0 as i32);
    } // label: bail
    mutex_unlock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
    return result;
    0 as i32
}

// source line 1203
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_del_hdr_proc_ctx_by_user(mut hdls: *mut ipa_ioc_del_hdr_proc_ctx, mut by_user: bool) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut result: i32 = 0 as i32;
    '__lbl_bail: {
        if ((((hdls) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ioc_del_hdr_proc_ctx)))) || ((((((*(hdls)).num_hdls) as i32)) == ((0 as i32))))) {
            {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_del_hdr_proc_ctx_by_user\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d bad parm\n\0".as_ptr()) as *const u8), ((b"ipa3_del_hdr_proc_ctx_by_user\0".as_ptr()) as *const u8), (1210 as i32)) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d bad parm\n\0".as_ptr()) as *const u8), ((b"ipa3_del_hdr_proc_ctx_by_user\0".as_ptr()) as *const u8), (1210 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d bad parm\n\0".as_ptr()) as *const u8), ((b"ipa3_del_hdr_proc_ctx_by_user\0".as_ptr()) as *const u8), (1210 as i32));
                        }
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((*(hdls)).num_hdls) as i32)))) { break '__kf_loop_1; }
                if (__ipa3_del_hdr_proc_ctx(((*((((&raw mut (*(hdls)).hdl)) as *mut ipa_hdr_proc_ctx_del)).wrapping_offset((i) as isize))).hdl, ((1 as i32)) != 0, by_user)) != 0 {
                    {
                        { static mut _rs__1: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"ipa3_del_hdr_proc_ctx_by_user\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d failed to del hdr %i\n\0".as_ptr()) as *const u8), ((b"ipa3_del_hdr_proc_ctx_by_user\0".as_ptr()) as *const u8), (1217 as i32), i) };
}
 };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to del hdr %i\n\0".as_ptr()) as *const u8), ((b"ipa3_del_hdr_proc_ctx_by_user\0".as_ptr()) as *const u8), (1217 as i32), i);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to del hdr %i\n\0".as_ptr()) as *const u8), ((b"ipa3_del_hdr_proc_ctx_by_user\0".as_ptr()) as *const u8), (1217 as i32), i);
                                }
                            }
                        }
                    }
                    ((*((((&raw mut (*(hdls)).hdl)) as *mut ipa_hdr_proc_ctx_del)).wrapping_offset((i) as isize))).status = ((1 as i32)).wrapping_neg();
                } else {
                    ((*((((&raw mut (*(hdls)).hdl)) as *mut ipa_hdr_proc_ctx_del)).wrapping_offset((i) as isize))).status = (0 as i32);
                }
            }
        }
        if ((*(hdls)).commit) != 0 {
            if ((((*((*(ipa3_ctx)).ctrl)).ipa3_commit_hdr).unwrap_unchecked())()) != 0 {
                result = ((1 as i32)).wrapping_neg();
                break '__lbl_bail;
            }
        }
        result = (0 as i32);
    } // label: bail
    mutex_unlock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
    return result;
    0 as i32
}

// source line 1246
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_del_hdr_proc_ctx(mut hdls: *mut ipa_ioc_del_hdr_proc_ctx) -> i32 {
    return ipa3_del_hdr_proc_ctx_by_user(hdls, ((0 as i32)) != 0);
}

// source line 1259
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_commit_hdr() -> i32 {
    let mut result: i32 = 0 as i32;
    '__lbl_bail: {
        result = ((14 as i32)).wrapping_neg();
        if (ipa3_commit_rt((0 as u32))) != 0 {
            return ((1 as i32)).wrapping_neg();
        }
        if (ipa3_commit_rt((((1 as i32)) as u32))) != 0 {
            return ((1 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
        if ((((*((*(ipa3_ctx)).ctrl)).ipa3_commit_hdr).unwrap_unchecked())()) != 0 {
            result = ((1 as i32)).wrapping_neg();
            break '__lbl_bail;
        }
        result = (0 as i32);
    } // label: bail
    mutex_unlock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
    return result;
    0 as i32
}

// source line 1293
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_reset_hdr(mut user_only: bool) -> i32 {
    let mut entry: *mut ipa3_hdr_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_hdr_entry);
    let mut next: *mut ipa3_hdr_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_hdr_entry);
    let mut ctx_entry: *mut ipa3_hdr_proc_ctx_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_hdr_proc_ctx_entry);
    let mut ctx_next: *mut ipa3_hdr_proc_ctx_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_hdr_proc_ctx_entry);
    let mut off_entry: *mut ipa_hdr_offset_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_hdr_offset_entry);
    let mut off_next: *mut ipa_hdr_offset_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_hdr_offset_entry);
    let mut ctx_off_entry: *mut ipa3_hdr_proc_ctx_offset_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_hdr_proc_ctx_offset_entry);
    let mut ctx_off_next: *mut ipa3_hdr_proc_ctx_offset_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_hdr_proc_ctx_offset_entry);
    let mut htbl_proc: *mut ipa3_hdr_proc_ctx_tbl = (((&raw mut (*(ipa3_ctx)).hdr_proc_ctx_tbl)) as *mut ipa3_hdr_proc_ctx_tbl);
    let mut hdr_tbl_loc: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    if (ipa3_reset_rt((0 as u32), user_only)) != 0 {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_reset_hdr\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d fail to reset v4 rt\n\0".as_ptr()) as *const u8), ((b"ipa3_reset_hdr\0".as_ptr()) as *const u8), (1312 as i32)) };
}
 };
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to reset v4 rt\n\0".as_ptr()) as *const u8), ((b"ipa3_reset_hdr\0".as_ptr()) as *const u8), (1312 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to reset v4 rt\n\0".as_ptr()) as *const u8), ((b"ipa3_reset_hdr\0".as_ptr()) as *const u8), (1312 as i32));
                }
            }
        }
    }
    if (ipa3_reset_rt((((1 as i32)) as u32), user_only)) != 0 {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_reset_hdr\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d fail to reset v6 rt\n\0".as_ptr()) as *const u8), ((b"ipa3_reset_hdr\0".as_ptr()) as *const u8), (1314 as i32)) };
}
 };
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to reset v6 rt\n\0".as_ptr()) as *const u8), ((b"ipa3_reset_hdr\0".as_ptr()) as *const u8), (1314 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to reset v6 rt\n\0".as_ptr()) as *const u8), ((b"ipa3_reset_hdr\0".as_ptr()) as *const u8), (1314 as i32));
                }
            }
        }
    }
    mutex_lock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d reset hdr\n\0".as_ptr()) as *const u8), ((b"ipa3_reset_hdr\0".as_ptr()) as *const u8), (1317 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d reset hdr\n\0".as_ptr()) as *const u8), ((b"ipa3_reset_hdr\0".as_ptr()) as *const u8), (1317 as i32));
                }
            }
        }
    }
    {
        hdr_tbl_loc = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = hdr_tbl_loc; let __nv = (__old).wrapping_add(1); hdr_tbl_loc = __nv; __old }; }
            if !(((hdr_tbl_loc) < ((((2 as i32)) as u32)))) { break '__kf_loop_1; }
            {
                { { let __v: *mut ipa3_hdr_entry = { {
}
((((((((*((((&raw mut ((*((((&raw mut (*(ipa3_ctx)).hdr_tbl)) as *mut ipa3_hdr_tbl)).wrapping_offset((hdr_tbl_loc) as isize))).head_hdr_entry_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_hdr_entry) }; entry = __v; __v }; { let __v: *mut ipa3_hdr_entry = { {
}
(((((((((*(entry)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_hdr_entry) }; next = __v; __v } };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { { let __v: *mut ipa3_hdr_entry = next; entry = __v; __v }; { let __v: *mut ipa3_hdr_entry = { {
}
(((((((((*(next)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_hdr_entry) }; next = __v; __v } }; }
                    if !((!((list_is_head((((((&raw mut (*(entry)).link)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((((&raw mut (*(ipa3_ctx)).hdr_tbl)) as *mut ipa3_hdr_tbl)).wrapping_offset((hdr_tbl_loc) as isize))).head_hdr_entry_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
                    if (!((strcmp((((((&raw mut (*(entry)).name)) as *mut u8)) as *const u8), ((b"ipa_lan_hdr\0".as_ptr()) as *const u8))) != 0)) {
                        {
                            (0 as i32);
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Trying to remove hdr %s offset=%u\n\0".as_ptr()) as *const u8), ((b"ipa3_reset_hdr\0".as_ptr()) as *const u8), (1325 as i32), (((&raw mut (*(entry)).name)) as *mut u8), (*((*(entry)).offset_entry)).offset);
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Trying to remove hdr %s offset=%u\n\0".as_ptr()) as *const u8), ((b"ipa3_reset_hdr\0".as_ptr()) as *const u8), (1325 as i32), (((&raw mut (*(entry)).name)) as *mut u8), (*((*(entry)).offset_entry)).offset);
                                    }
                                }
                            }
                        }
                        if (!(((*((*(entry)).offset_entry)).offset) != 0)) {
                            {
                                (0 as i32);
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d skip default header\n\0".as_ptr()) as *const u8), ((b"ipa3_reset_hdr\0".as_ptr()) as *const u8), (1327 as i32));
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d skip default header\n\0".as_ptr()) as *const u8), ((b"ipa3_reset_hdr\0".as_ptr()) as *const u8), (1327 as i32));
                                        }
                                    }
                                }
                            }
                            continue '__kf_loop_2;
                        }
                    }
                    if ((ipa3_id_find((((*(entry)).id) as u32))) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) {
                        mutex_unlock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
                        {
                            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_reset_hdr\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d Invalid header ID\n\0".as_ptr()) as *const u8), ((b"ipa3_reset_hdr\0".as_ptr()) as *const u8), (1334 as i32)) };
}
 };
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Invalid header ID\n\0".as_ptr()) as *const u8), ((b"ipa3_reset_hdr\0".as_ptr()) as *const u8), (1334 as i32));
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Invalid header ID\n\0".as_ptr()) as *const u8), ((b"ipa3_reset_hdr\0".as_ptr()) as *const u8), (1334 as i32));
                                    }
                                }
                            }
                        }
                        (0 as i32);
                        return ((14 as i32)).wrapping_neg();
                    }
                    if (((!(user_only))) || (((((*(entry)).ipacm_installed) as i32)) != 0)) {
                        if !((*(entry)).proc_ctx).is_null() {
                            (*((*(entry)).proc_ctx)).hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_hdr_entry);
                            (*(entry)).proc_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_hdr_proc_ctx_entry);
                        }
                        (*((*(entry)).offset_entry)).ipacm_installed = ((0 as i32)) != 0;
                        list_move((((&raw mut (*((*(entry)).offset_entry)).link)) as *mut list_head), (((((((&raw mut ((*((((&raw mut (*(ipa3_ctx)).hdr_tbl)) as *mut ipa3_hdr_tbl)).wrapping_offset((hdr_tbl_loc) as isize))).head_free_offset_list)) as *mut list_head)).wrapping_offset(((*((*(entry)).offset_entry)).bin) as isize))) as *mut list_head));
                        list_del((((&raw mut (*(entry)).link)) as *mut list_head));
                        { let __lp = ((&raw mut ((*((((&raw mut (*(ipa3_ctx)).hdr_tbl)) as *mut ipa3_hdr_tbl)).wrapping_offset((hdr_tbl_loc) as isize))).hdr_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                        (*(entry)).ref_cnt = (0 as u32);
                        (*(entry)).cookie = (0 as u32);
                        ipa3_id_remove((((*(entry)).id) as u32));
                        kmem_cache_free((*(ipa3_ctx)).hdr_cache, ((entry) as *mut core::ffi::c_void));
                    }
                }
            }
            if (!(user_only)) {
                {
                    i = (0 as i32);
                    let mut __kf_first_3: bool = true;
                    '__kf_loop_3: loop {
                        if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < ((6 as i32)))) { break '__kf_loop_3; }
                        {
                            { { let __v: *mut ipa_hdr_offset_entry = { {
}
((((((((*((((((((&raw mut ((*((((&raw mut (*(ipa3_ctx)).hdr_tbl)) as *mut ipa3_hdr_tbl)).wrapping_offset((hdr_tbl_loc) as isize))).head_offset_list)) as *mut list_head)).wrapping_offset((i) as isize))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa_hdr_offset_entry) }; off_entry = __v; __v }; { let __v: *mut ipa_hdr_offset_entry = { {
}
(((((((((*(off_entry)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa_hdr_offset_entry) }; off_next = __v; __v } };
                            let mut __kf_first_4: bool = true;
                            '__kf_loop_4: loop {
                                if __kf_first_4 { __kf_first_4 = false; } else { { { let __v: *mut ipa_hdr_offset_entry = off_next; off_entry = __v; __v }; { let __v: *mut ipa_hdr_offset_entry = { {
}
(((((((((*(off_next)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa_hdr_offset_entry) }; off_next = __v; __v } }; }
                                if !((!((list_is_head((((((&raw mut (*(off_entry)).link)) as *mut list_head)) as *const list_head), (((((((((&raw mut ((*((((&raw mut (*(ipa3_ctx)).hdr_tbl)) as *mut ipa3_hdr_tbl)).wrapping_offset((hdr_tbl_loc) as isize))).head_offset_list)) as *mut list_head)).wrapping_offset((i) as isize))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_4; }
                                if (((*(off_entry)).offset) == ((0 as u32))) {
                                    continue '__kf_loop_4;
                                }
                                list_del((((&raw mut (*(off_entry)).link)) as *mut list_head));
                                kmem_cache_free((*(ipa3_ctx)).hdr_offset_cache, ((off_entry) as *mut core::ffi::c_void));
                            }
                        }
                        {
                            { { let __v: *mut ipa_hdr_offset_entry = { {
}
((((((((*((((((((&raw mut ((*((((&raw mut (*(ipa3_ctx)).hdr_tbl)) as *mut ipa3_hdr_tbl)).wrapping_offset((hdr_tbl_loc) as isize))).head_free_offset_list)) as *mut list_head)).wrapping_offset((i) as isize))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa_hdr_offset_entry) }; off_entry = __v; __v }; { let __v: *mut ipa_hdr_offset_entry = { {
}
(((((((((*(off_entry)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa_hdr_offset_entry) }; off_next = __v; __v } };
                            let mut __kf_first_5: bool = true;
                            '__kf_loop_5: loop {
                                if __kf_first_5 { __kf_first_5 = false; } else { { { let __v: *mut ipa_hdr_offset_entry = off_next; off_entry = __v; __v }; { let __v: *mut ipa_hdr_offset_entry = { {
}
(((((((((*(off_next)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa_hdr_offset_entry) }; off_next = __v; __v } }; }
                                if !((!((list_is_head((((((&raw mut (*(off_entry)).link)) as *mut list_head)) as *const list_head), (((((((((&raw mut ((*((((&raw mut (*(ipa3_ctx)).hdr_tbl)) as *mut ipa3_hdr_tbl)).wrapping_offset((hdr_tbl_loc) as isize))).head_free_offset_list)) as *mut list_head)).wrapping_offset((i) as isize))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_5; }
                                list_del((((&raw mut (*(off_entry)).link)) as *mut list_head));
                                kmem_cache_free((*(ipa3_ctx)).hdr_offset_cache, ((off_entry) as *mut core::ffi::c_void));
                            }
                        }
                    }
                }
                ((*((((&raw mut (*(ipa3_ctx)).hdr_tbl)) as *mut ipa3_hdr_tbl)).wrapping_offset((hdr_tbl_loc) as isize))).end = (((8 as i32)) as u32);
                ((*((((&raw mut (*(ipa3_ctx)).hdr_tbl)) as *mut ipa3_hdr_tbl)).wrapping_offset((hdr_tbl_loc) as isize))).hdr_cnt = (((1 as i32)) as u32);
            }
        }
    }
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d reset hdr proc ctx\n\0".as_ptr()) as *const u8), ((b"ipa3_reset_hdr\0".as_ptr()) as *const u8), (1392 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d reset hdr proc ctx\n\0".as_ptr()) as *const u8), ((b"ipa3_reset_hdr\0".as_ptr()) as *const u8), (1392 as i32));
                }
            }
        }
    }
    {
        { { let __v: *mut ipa3_hdr_proc_ctx_entry = { {
}
((((((((*((((&raw mut (*(htbl_proc)).head_proc_ctx_entry_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_hdr_proc_ctx_entry) }; ctx_entry = __v; __v }; { let __v: *mut ipa3_hdr_proc_ctx_entry = { {
}
(((((((((*(ctx_entry)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_hdr_proc_ctx_entry) }; ctx_next = __v; __v } };
        let mut __kf_first_6: bool = true;
        '__kf_loop_6: loop {
            if __kf_first_6 { __kf_first_6 = false; } else { { { let __v: *mut ipa3_hdr_proc_ctx_entry = ctx_next; ctx_entry = __v; __v }; { let __v: *mut ipa3_hdr_proc_ctx_entry = { {
}
(((((((((*(ctx_next)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_hdr_proc_ctx_entry) }; ctx_next = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(ctx_entry)).link)) as *mut list_head)) as *const list_head), (((((&raw mut (*(htbl_proc)).head_proc_ctx_entry_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_6; }
            if ((ipa3_id_find((((*(ctx_entry)).id) as u32))) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) {
                mutex_unlock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
                {
                    { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_reset_hdr\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d Invalid proc header ID\n\0".as_ptr()) as *const u8), ((b"ipa3_reset_hdr\0".as_ptr()) as *const u8), (1401 as i32)) };
}
 };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Invalid proc header ID\n\0".as_ptr()) as *const u8), ((b"ipa3_reset_hdr\0".as_ptr()) as *const u8), (1401 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Invalid proc header ID\n\0".as_ptr()) as *const u8), ((b"ipa3_reset_hdr\0".as_ptr()) as *const u8), (1401 as i32));
                            }
                        }
                    }
                }
                (0 as i32);
                return ((14 as i32)).wrapping_neg();
            }
            if (((!(user_only))) || (((((*(ctx_entry)).ipacm_installed) as i32)) != 0)) {
                list_move((((&raw mut (*((*(ctx_entry)).offset_entry)).link)) as *mut list_head), (((((((&raw mut (*(htbl_proc)).head_free_offset_list)) as *mut list_head)).wrapping_offset(((*((*(ctx_entry)).offset_entry)).bin) as isize))) as *mut list_head));
                list_del((((&raw mut (*(ctx_entry)).link)) as *mut list_head));
                { let __lp = ((&raw mut (*(htbl_proc)).proc_ctx_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                (*(ctx_entry)).ref_cnt = (0 as u32);
                (*(ctx_entry)).cookie = (0 as u32);
                ipa3_id_remove((((*(ctx_entry)).id) as u32));
                kmem_cache_free((*(ipa3_ctx)).hdr_proc_ctx_cache, ((ctx_entry) as *mut core::ffi::c_void));
            }
        }
    }
    if (!(user_only)) {
        {
            i = (0 as i32);
            let mut __kf_first_7: bool = true;
            '__kf_loop_7: loop {
                if __kf_first_7 { __kf_first_7 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((2 as i32)))) { break '__kf_loop_7; }
                {
                    { { let __v: *mut ipa3_hdr_proc_ctx_offset_entry = { {
}
((((((((*((((((((&raw mut (*(htbl_proc)).head_offset_list)) as *mut list_head)).wrapping_offset((i) as isize))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_hdr_proc_ctx_offset_entry) }; ctx_off_entry = __v; __v }; { let __v: *mut ipa3_hdr_proc_ctx_offset_entry = { {
}
(((((((((*(ctx_off_entry)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_hdr_proc_ctx_offset_entry) }; ctx_off_next = __v; __v } };
                    let mut __kf_first_8: bool = true;
                    '__kf_loop_8: loop {
                        if __kf_first_8 { __kf_first_8 = false; } else { { { let __v: *mut ipa3_hdr_proc_ctx_offset_entry = ctx_off_next; ctx_off_entry = __v; __v }; { let __v: *mut ipa3_hdr_proc_ctx_offset_entry = { {
}
(((((((((*(ctx_off_next)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_hdr_proc_ctx_offset_entry) }; ctx_off_next = __v; __v } }; }
                        if !((!((list_is_head((((((&raw mut (*(ctx_off_entry)).link)) as *mut list_head)) as *const list_head), (((((((((&raw mut (*(htbl_proc)).head_offset_list)) as *mut list_head)).wrapping_offset((i) as isize))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_8; }
                        list_del((((&raw mut (*(ctx_off_entry)).link)) as *mut list_head));
                        kmem_cache_free((*(ipa3_ctx)).hdr_proc_ctx_offset_cache, ((ctx_off_entry) as *mut core::ffi::c_void));
                    }
                }
                {
                    { { let __v: *mut ipa3_hdr_proc_ctx_offset_entry = { {
}
((((((((*((((((((&raw mut (*(htbl_proc)).head_free_offset_list)) as *mut list_head)).wrapping_offset((i) as isize))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_hdr_proc_ctx_offset_entry) }; ctx_off_entry = __v; __v }; { let __v: *mut ipa3_hdr_proc_ctx_offset_entry = { {
}
(((((((((*(ctx_off_entry)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_hdr_proc_ctx_offset_entry) }; ctx_off_next = __v; __v } };
                    let mut __kf_first_9: bool = true;
                    '__kf_loop_9: loop {
                        if __kf_first_9 { __kf_first_9 = false; } else { { { let __v: *mut ipa3_hdr_proc_ctx_offset_entry = ctx_off_next; ctx_off_entry = __v; __v }; { let __v: *mut ipa3_hdr_proc_ctx_offset_entry = { {
}
(((((((((*(ctx_off_next)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_hdr_proc_ctx_offset_entry) }; ctx_off_next = __v; __v } }; }
                        if !((!((list_is_head((((((&raw mut (*(ctx_off_entry)).link)) as *mut list_head)) as *const list_head), (((((((((&raw mut (*(htbl_proc)).head_free_offset_list)) as *mut list_head)).wrapping_offset((i) as isize))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_9; }
                        list_del((((&raw mut (*(ctx_off_entry)).link)) as *mut list_head));
                        kmem_cache_free((*(ipa3_ctx)).hdr_proc_ctx_offset_cache, ((ctx_off_entry) as *mut core::ffi::c_void));
                    }
                }
            }
        }
        (*(htbl_proc)).end = (0 as u32);
        (*(htbl_proc)).proc_ctx_cnt = (0 as u32);
    }
    if ((((*((*(ipa3_ctx)).ctrl)).ipa3_commit_hdr).unwrap_unchecked())()) != 0 {
        {
            { {
}
_printk(((b"\x013ipa %s:%d fail to commit hdr\n\0".as_ptr()) as *const u8), ((b"ipa3_reset_hdr\0".as_ptr()) as *const u8), (1447 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to commit hdr\n\0".as_ptr()) as *const u8), ((b"ipa3_reset_hdr\0".as_ptr()) as *const u8), (1447 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to commit hdr\n\0".as_ptr()) as *const u8), ((b"ipa3_reset_hdr\0".as_ptr()) as *const u8), (1447 as i32));
                    }
                }
            }
        }
        (0 as i32);
        mutex_unlock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
        return ((14 as i32)).wrapping_neg();
    }
    mutex_unlock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
    return (0 as i32);
}

// source line 1458
unsafe extern "C" fn __ipa_find_hdr(mut name: *const u8) -> *mut ipa3_hdr_entry {
    let mut entry: *mut ipa3_hdr_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_hdr_entry);
    let mut hdr_tbl_loc: u32 = 0 as u32;
    if ((strnlen(name, (((32 as i32)) as u64))) == ((((32 as i32)) as u64))) {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"__ipa_find_hdr\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d Header name too long: %s\n\0".as_ptr()) as *const u8), ((b"__ipa_find_hdr\0".as_ptr()) as *const u8), (1464 as i32), name) };
}
 };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Header name too long: %s\n\0".as_ptr()) as *const u8), ((b"__ipa_find_hdr\0".as_ptr()) as *const u8), (1464 as i32), name);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Header name too long: %s\n\0".as_ptr()) as *const u8), ((b"__ipa_find_hdr\0".as_ptr()) as *const u8), (1464 as i32), name);
                    }
                }
            }
        }
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_hdr_entry);
    }
    {
        hdr_tbl_loc = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = hdr_tbl_loc; let __nv = (__old).wrapping_add(1); hdr_tbl_loc = __nv; __old }; }
            if !(((hdr_tbl_loc) < ((((2 as i32)) as u32)))) { break '__kf_loop_1; }
            {
                entry = { {
}
((((((((*((((&raw mut ((*((((&raw mut (*(ipa3_ctx)).hdr_tbl)) as *mut ipa3_hdr_tbl)).wrapping_offset((hdr_tbl_loc) as isize))).head_hdr_entry_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_hdr_entry) };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut ipa3_hdr_entry = { {
}
(((((((((*(entry)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_hdr_entry) }; entry = __v; __v }; }
                    if !((!((list_is_head((((((&raw mut (*(entry)).link)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((((&raw mut (*(ipa3_ctx)).hdr_tbl)) as *mut ipa3_hdr_tbl)).wrapping_offset((hdr_tbl_loc) as isize))).head_hdr_entry_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
                    if (!((strcmp(name, (((((&raw mut (*(entry)).name)) as *mut u8)) as *const u8))) != 0)) {
                        return entry;
                    }
                }
            }
        }
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_hdr_entry);
}

// source line 1479
unsafe extern "C" fn __ipa_find_hdr_proc_ctx(mut name: *const u8) -> *mut ipa3_hdr_proc_ctx_entry {
    let mut entry: *mut ipa3_hdr_entry = __ipa_find_hdr(name);
    if ((!(entry).is_null()) && (!((*(entry)).proc_ctx).is_null())) {
        return (*(entry)).proc_ctx;
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_hdr_proc_ctx_entry);
}

// source line 1501
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_get_hdr(mut lookup: *mut ipa_ioc_get_hdr) -> i32 {
    let mut entry: *mut ipa3_hdr_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_hdr_entry);
    let mut result: i32 = ((1 as i32)).wrapping_neg();
    if ((lookup) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ioc_get_hdr))) {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa_get_hdr\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d bad parm\n\0".as_ptr()) as *const u8), ((b"ipa_get_hdr\0".as_ptr()) as *const u8), (1507 as i32)) };
}
 };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d bad parm\n\0".as_ptr()) as *const u8), ((b"ipa_get_hdr\0".as_ptr()) as *const u8), (1507 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d bad parm\n\0".as_ptr()) as *const u8), ((b"ipa_get_hdr\0".as_ptr()) as *const u8), (1507 as i32));
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
    (*((((&raw mut (*(lookup)).name)) as *mut u8)).wrapping_offset(((31 as i32)) as isize)) = (0 as u8);
    entry = __ipa_find_hdr((((((&raw mut (*(lookup)).name)) as *mut u8)) as *const u8));
    if !(entry).is_null() {
        (*(lookup)).hdl = (((*(entry)).id) as u32);
        result = (0 as i32);
    }
    mutex_unlock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
    return result;
}

// source line 1534
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_get_hdr_offset(mut name: *mut u8, mut offset: *mut u32) -> i32 {
    let mut entry: *mut ipa3_hdr_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_hdr_entry);
    let mut result: i32 = ((1 as i32)).wrapping_neg();
    if (((!(!(name).is_null()))) || ((!(!(offset).is_null())))) {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_get_hdr_offset\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d bad parm\n\0".as_ptr()) as *const u8), ((b"ipa3_get_hdr_offset\0".as_ptr()) as *const u8), (1539 as i32)) };
}
 };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d bad parm\n\0".as_ptr()) as *const u8), ((b"ipa3_get_hdr_offset\0".as_ptr()) as *const u8), (1539 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d bad parm\n\0".as_ptr()) as *const u8), ((b"ipa3_get_hdr_offset\0".as_ptr()) as *const u8), (1539 as i32));
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
    (*(name).wrapping_offset(((31 as i32)) as isize)) = (0 as u8);
    entry = __ipa_find_hdr(((name) as *const u8));
    if ((!(entry).is_null()) && (!((*(entry)).offset_entry).is_null())) {
        (*(offset)) = (*((*(entry)).offset_entry)).offset;
        result = (0 as i32);
    }
    mutex_unlock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
    return result;
}

// source line 1567
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_get_hdr_proc_ctx_hdl(mut lookup: *mut ipa_ioc_get_hdr) -> i32 {
    let mut entry: *mut ipa3_hdr_proc_ctx_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_hdr_proc_ctx_entry);
    let mut result: i32 = ((1 as i32)).wrapping_neg();
    if ((lookup) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ioc_get_hdr))) {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_get_hdr_proc_ctx_hdl\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d bad parm\n\0".as_ptr()) as *const u8), ((b"ipa3_get_hdr_proc_ctx_hdl\0".as_ptr()) as *const u8), (1572 as i32)) };
}
 };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d bad parm\n\0".as_ptr()) as *const u8), ((b"ipa3_get_hdr_proc_ctx_hdl\0".as_ptr()) as *const u8), (1572 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d bad parm\n\0".as_ptr()) as *const u8), ((b"ipa3_get_hdr_proc_ctx_hdl\0".as_ptr()) as *const u8), (1572 as i32));
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
    (*((((&raw mut (*(lookup)).name)) as *mut u8)).wrapping_offset(((31 as i32)) as isize)) = (0 as u8);
    entry = __ipa_find_hdr_proc_ctx((((((&raw mut (*(lookup)).name)) as *mut u8)) as *const u8));
    if !(entry).is_null() {
        (*(lookup)).hdl = (((*(entry)).id) as u32);
        result = (0 as i32);
    }
    mutex_unlock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
    return result;
}

// source line 1602
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_get_hdr_proc_ctx_offset(mut name: *mut u8, mut offset: *mut u32) -> i32 {
    let mut entry: *mut ipa3_hdr_proc_ctx_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_hdr_proc_ctx_entry);
    let mut result: i32 = ((1 as i32)).wrapping_neg();
    if (((!(!(name).is_null()))) || ((!(!(offset).is_null())))) {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_get_hdr_proc_ctx_offset\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d bad parm\n\0".as_ptr()) as *const u8), ((b"ipa3_get_hdr_proc_ctx_offset\0".as_ptr()) as *const u8), (1608 as i32)) };
}
 };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d bad parm\n\0".as_ptr()) as *const u8), ((b"ipa3_get_hdr_proc_ctx_offset\0".as_ptr()) as *const u8), (1608 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d bad parm\n\0".as_ptr()) as *const u8), ((b"ipa3_get_hdr_proc_ctx_offset\0".as_ptr()) as *const u8), (1608 as i32));
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
    (*(name).wrapping_offset(((31 as i32)) as isize)) = (0 as u8);
    entry = __ipa_find_hdr_proc_ctx(((name) as *const u8));
    if ((!(entry).is_null()) && (!((*(entry)).offset_entry).is_null())) {
        (*(offset)) = (((((*((*(entry)).offset_entry)).offset).wrapping_add(((*(ipa3_ctx)).hdr_proc_ctx_tbl).start_offset))) >> (((5 as i32)) as u32));
        result = (0 as i32);
    }
    mutex_unlock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
    return result;
}

// source line 1633
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __ipa3_release_hdr(mut hdr_hdl: u32) -> i32 {
    let mut result: i32 = 0 as i32;
    '__lbl_bail: {
        result = (0 as i32);
        if (__ipa3_del_hdr(hdr_hdl, ((0 as i32)) != 0)) != 0 {
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to del hdr %x\n\0".as_ptr()) as *const u8), ((b"__ipa3_release_hdr\0".as_ptr()) as *const u8), (1638 as i32), hdr_hdl);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to del hdr %x\n\0".as_ptr()) as *const u8), ((b"__ipa3_release_hdr\0".as_ptr()) as *const u8), (1638 as i32), hdr_hdl);
                        }
                    }
                }
            }
            result = ((14 as i32)).wrapping_neg();
            break '__lbl_bail;
        }
        if ((((*((*(ipa3_ctx)).ctrl)).ipa3_commit_hdr).unwrap_unchecked())()) != 0 {
            {
                { {
}
_printk(((b"\x013ipa %s:%d fail to commit hdr\n\0".as_ptr()) as *const u8), ((b"__ipa3_release_hdr\0".as_ptr()) as *const u8), (1645 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to commit hdr\n\0".as_ptr()) as *const u8), ((b"__ipa3_release_hdr\0".as_ptr()) as *const u8), (1645 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to commit hdr\n\0".as_ptr()) as *const u8), ((b"__ipa3_release_hdr\0".as_ptr()) as *const u8), (1645 as i32));
                        }
                    }
                }
            }
            result = ((14 as i32)).wrapping_neg();
            break '__lbl_bail;
        }
    } // label: bail
    return result;
    0 as i32
}

// source line 1661
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __ipa3_release_hdr_proc_ctx(mut proc_ctx_hdl: u32) -> i32 {
    let mut result: i32 = 0 as i32;
    '__lbl_bail: {
        result = (0 as i32);
        if (__ipa3_del_hdr_proc_ctx(proc_ctx_hdl, ((1 as i32)) != 0, ((0 as i32)) != 0)) != 0 {
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to del hdr %x\n\0".as_ptr()) as *const u8), ((b"__ipa3_release_hdr_proc_ctx\0".as_ptr()) as *const u8), (1666 as i32), proc_ctx_hdl);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to del hdr %x\n\0".as_ptr()) as *const u8), ((b"__ipa3_release_hdr_proc_ctx\0".as_ptr()) as *const u8), (1666 as i32), proc_ctx_hdl);
                        }
                    }
                }
            }
            result = ((14 as i32)).wrapping_neg();
            break '__lbl_bail;
        }
        if ((((*((*(ipa3_ctx)).ctrl)).ipa3_commit_hdr).unwrap_unchecked())()) != 0 {
            {
                { {
}
_printk(((b"\x013ipa %s:%d fail to commit hdr\n\0".as_ptr()) as *const u8), ((b"__ipa3_release_hdr_proc_ctx\0".as_ptr()) as *const u8), (1673 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to commit hdr\n\0".as_ptr()) as *const u8), ((b"__ipa3_release_hdr_proc_ctx\0".as_ptr()) as *const u8), (1673 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to commit hdr\n\0".as_ptr()) as *const u8), ((b"__ipa3_release_hdr_proc_ctx\0".as_ptr()) as *const u8), (1673 as i32));
                        }
                    }
                }
            }
            result = ((14 as i32)).wrapping_neg();
            break '__lbl_bail;
        }
    } // label: bail
    return result;
    0 as i32
}

// source line 1690
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_put_hdr(mut hdr_hdl: u32) -> i32 {
    let mut entry: *mut ipa3_hdr_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_hdr_entry);
    let mut result: i32 = 0 as i32;
    '__lbl_bail: {
        result = ((14 as i32)).wrapping_neg();
        mutex_lock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
        entry = ((ipa3_id_find(hdr_hdl)) as *mut ipa3_hdr_entry);
        if ((entry) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_hdr_entry))) {
            {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_put_hdr\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d lookup failed\n\0".as_ptr()) as *const u8), ((b"ipa3_put_hdr\0".as_ptr()) as *const u8), (1699 as i32)) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d lookup failed\n\0".as_ptr()) as *const u8), ((b"ipa3_put_hdr\0".as_ptr()) as *const u8), (1699 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d lookup failed\n\0".as_ptr()) as *const u8), ((b"ipa3_put_hdr\0".as_ptr()) as *const u8), (1699 as i32));
                        }
                    }
                }
            }
            result = ((22 as i32)).wrapping_neg();
            break '__lbl_bail;
        }
        if (((*(entry)).cookie) != ((((1468208647 as i32)) as u32))) {
            {
                { static mut _rs__1: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"ipa3_put_hdr\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d invalid header entry\n\0".as_ptr()) as *const u8), ((b"ipa3_put_hdr\0".as_ptr()) as *const u8), (1705 as i32)) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d invalid header entry\n\0".as_ptr()) as *const u8), ((b"ipa3_put_hdr\0".as_ptr()) as *const u8), (1705 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d invalid header entry\n\0".as_ptr()) as *const u8), ((b"ipa3_put_hdr\0".as_ptr()) as *const u8), (1705 as i32));
                        }
                    }
                }
            }
            result = ((22 as i32)).wrapping_neg();
            break '__lbl_bail;
        }
        result = (0 as i32);
    } // label: bail
    mutex_unlock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
    return result;
    0 as i32
}

// source line 1728
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_copy_hdr(mut copy: *mut ipa_ioc_copy_hdr) -> i32 {
    let mut entry: *mut ipa3_hdr_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_hdr_entry);
    let mut result: i32 = ((14 as i32)).wrapping_neg();
    if ((copy) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ioc_copy_hdr))) {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_copy_hdr\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d bad parm\n\0".as_ptr()) as *const u8), ((b"ipa3_copy_hdr\0".as_ptr()) as *const u8), (1734 as i32)) };
}
 };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d bad parm\n\0".as_ptr()) as *const u8), ((b"ipa3_copy_hdr\0".as_ptr()) as *const u8), (1734 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d bad parm\n\0".as_ptr()) as *const u8), ((b"ipa3_copy_hdr\0".as_ptr()) as *const u8), (1734 as i32));
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
    (*((((&raw mut (*(copy)).name)) as *mut u8)).wrapping_offset(((31 as i32)) as isize)) = (0 as u8);
    entry = __ipa_find_hdr((((((&raw mut (*(copy)).name)) as *mut u8)) as *const u8));
    if !(entry).is_null() {
        memcpy((((((&raw mut (*(copy)).hdr)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(entry)).hdr)) as *mut u8)) as *const core::ffi::c_void), (((*(entry)).hdr_len) as u64));
        (*(copy)).hdr_len = (((*(entry)).hdr_len) as u8);
        (*(copy)).r#type = (*(entry)).r#type;
        (*(copy)).is_partial = (*(entry)).is_partial;
        (*(copy)).is_eth2_ofst_valid = (*(entry)).is_eth2_ofst_valid;
        (*(copy)).eth2_ofst = (*(entry)).eth2_ofst;
        result = (0 as i32);
    }
    mutex_unlock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
    return result;
}

// source line 1761
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_get_hdr_bin_size(mut index: i32) -> u32 {
    if ((((index) < ((0 as i32)))) || (((index) >= ((6 as i32))))) {
        return (!((0 as u32)));
    }
    return (*((((&raw const (ipa_hdr_bin_sz))) as *const u32)).wrapping_offset((index) as isize));
}

