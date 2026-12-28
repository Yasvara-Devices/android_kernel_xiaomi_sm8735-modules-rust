// ===========================================================================
// LAYER 1: Module Core Logic — hal_srng
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/hal/wifi3.0/hal_srng.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_t10_hal_read32_mb"]
    fn hal_read32_mb(hal_soc: *mut hal_soc, offset: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_t10_hal_write32_mb"]
    fn hal_write32_mb(hal_soc: *mut hal_soc, offset: u32, value: u32);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    #[unsafe(no_mangle)]
    #[used(compiler)]
    pub static mut gtcl_data_symbol: tcl_data_cmd = unsafe { core::mem::zeroed() };
}
pub use __globals::gtcl_data_symbol;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_hal_set_one_shadow_config: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad hal_set_one_shadow_config ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_hal_construct_srng_shadow_regs: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad hal_construct_srng_shadow_regs ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_hal_get_shadow_config: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad hal_get_shadow_config ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_hal_get_shadow_v3_config: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad hal_get_shadow_v3_config ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_hal_get_target_type: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad hal_get_target_type ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_hal_attach: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad hal_attach ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_hal_get_meminfo: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad hal_get_meminfo ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_hal_detach: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad hal_detach ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_hal_reo_read_write_ctrl_ix: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad hal_reo_read_write_ctrl_ix ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_hal_srng_dst_set_hp_paddr_confirm: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad hal_srng_dst_set_hp_paddr_confirm ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_hal_srng_dst_init_hp: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad hal_srng_dst_init_hp ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_hal_srng_dst_update_hp_addr: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad hal_srng_dst_update_hp_addr ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_hal_srng_setup_idx: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad hal_srng_setup_idx ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_hal_srng_setup: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad hal_srng_setup ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_hal_srng_cleanup: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad hal_srng_cleanup ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_hal_srng_get_entrysize: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad hal_srng_get_entrysize ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_hal_srng_max_entries: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad hal_srng_max_entries ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_hal_get_srng_params: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad hal_get_srng_params ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_hal_set_low_threshold: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad hal_set_low_threshold ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_hal_srng_rtpm_access_end: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad hal_srng_rtpm_access_end ; .previous");

// source line 121
unsafe extern "C" fn hal_reg_write_fail_history_init(mut hal: *mut hal_soc) {
}

// source line 135
unsafe extern "C" fn hal_get_srng_ring_id(mut hal: *mut hal_soc, mut ring_type: i32, mut ring_num: i32, mut mac_id: i32) -> i32 {
    let mut ring_config: *mut hal_hw_srng_config = (((((*(hal)).hw_srng_table).wrapping_offset((ring_type) as isize))) as *mut hal_hw_srng_config);
    let mut ring_id: i32 = 0 as i32;
    if ((ring_num) >= ((((*(ring_config)).max_rings) as i32))) {
        qdf_trace_msg((((63 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: ring_num exceeded maximum no. of supported rings\0".as_ptr()) as *const u8), ((b"hal_get_srng_ring_id\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if ((((((*(ring_config)).lmac_ring) as i32)) != 0) && ((!((*(ring_config)).dmac_cmn_ring)))) {
        ring_id = (((((*(ring_config)).start_ring_id).wrapping_add(ring_num))).wrapping_add(((mac_id).wrapping_mul((16 as i32)))));
    } else {
        ring_id = (((*(ring_config)).start_ring_id).wrapping_add(ring_num));
    }
    return ring_id;
}

// source line 164
unsafe extern "C" fn hal_get_srng(mut hal: *mut hal_soc, mut ring_id: i32) -> *mut hal_srng {
    return (((((((&raw mut (*(hal)).srng_list)) as *mut hal_srng)).wrapping_offset((ring_id) as isize))) as *mut hal_srng);
}

// source line 173
unsafe extern "C" fn hal_update_srng_hp_tp_address(mut hal_soc: *mut hal_soc, mut shadow_config_index: i32, mut ring_type: i32, mut ring_num: i32) {
    let mut srng: *mut hal_srng = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hal_srng);
    let mut ring_id: i32 = 0 as i32;
    let mut ring_config: *mut hal_hw_srng_config = (((((*(hal_soc)).hw_srng_table).wrapping_offset((ring_type) as isize))) as *mut hal_hw_srng_config);
    ring_id = hal_get_srng_ring_id(hal_soc, ring_type, ring_num, (0 as i32));
    if ((ring_id) < ((0 as i32))) {
        return;
    }
    srng = hal_get_srng(hal_soc, ring_id);
    if (((*(ring_config)).ring_dir) == ((((1 as i32)) as u32))) {
        (((*(srng)).u).dst_ring).tp_addr = ((((((*(hal_soc)).dev_base_addr) as *mut u8).wrapping_offset(((((1284 as i32)).wrapping_add((((4 as i32)).wrapping_mul(shadow_config_index))))) as isize) as *mut core::ffi::c_void)) as *mut u32);
        __qdf_trace_noop((((70 as i32)) as u32), ((b"tp_addr=%pK dev base addr %pK index %u\0".as_ptr()) as *const u8), (((*(srng)).u).dst_ring).tp_addr, (*(hal_soc)).dev_base_addr, shadow_config_index);
    } else {
        (((*(srng)).u).src_ring).hp_addr = ((((((*(hal_soc)).dev_base_addr) as *mut u8).wrapping_offset(((((1284 as i32)).wrapping_add((((4 as i32)).wrapping_mul(shadow_config_index))))) as isize) as *mut core::ffi::c_void)) as *mut u32);
        __qdf_trace_noop((((70 as i32)) as u32), ((b"hp_addr=%pK dev base addr %pK index %u\0".as_ptr()) as *const u8), (((*(srng)).u).src_ring).hp_addr, (*(hal_soc)).dev_base_addr, shadow_config_index);
    }
}

// source line 283
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hal_set_one_shadow_config(mut hal_soc: *mut core::ffi::c_void, mut ring_type: i32, mut ring_num: i32) -> u32 {
    let mut target_register: u32 = 0 as u32;
    let mut hal: *mut hal_soc = ((hal_soc) as *mut hal_soc);
    let mut srng_config: *mut hal_hw_srng_config = (((((*(hal)).hw_srng_table).wrapping_offset((ring_type) as isize))) as *mut hal_hw_srng_config);
    let mut shadow_config_index: i32 = (*(hal)).num_shadow_registers_configured;
    if ((shadow_config_index) >= ((40 as i32))) {
        {
            {
            }
        }
        return (((1 as i32)) as u32);
    }
    { let __lp = ((&raw mut (*(hal)).num_shadow_registers_configured)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    target_register = (*((((&raw mut (*(srng_config)).reg_start)) as *mut u32)).wrapping_offset(((1 as i32)) as isize));
    { let __old = target_register; let __nv = __old.wrapping_add((((((((*((((&raw mut (*(srng_config)).reg_size)) as *mut u16)).wrapping_offset(((1 as i32)) as isize))) as i32)).wrapping_mul(ring_num))) as u32)); target_register = __nv; __nv };
    if (((*(srng_config)).ring_dir) == ((((1 as i32)) as u32))) {
        { let __old = target_register; let __nv = __old.wrapping_add((((4 as i32)) as u32)); target_register = __nv; __nv };
    }
    ((*((((&raw mut (*(hal)).shadow_config)) as *mut hal_shadow_reg_cfg)).wrapping_offset((shadow_config_index) as isize))).addr = target_register;
    hal_update_srng_hp_tp_address(((hal_soc) as *mut hal_soc), shadow_config_index, ring_type, ring_num);
    __qdf_trace_noop((((70 as i32)) as u32), ((b"target_reg %x, shadow register 0x%x shadow_index 0x%x, ring_type %d, ring num %d\0".as_ptr()) as *const u8), target_register, (((1284 as i32)).wrapping_add((((4 as i32)).wrapping_mul(shadow_config_index)))), shadow_config_index, ring_type, ring_num);
    return (0 as u32);
}

// source line 324
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hal_construct_srng_shadow_regs(mut hal_soc: *mut core::ffi::c_void) -> u32 {
    let mut ring_type: i32 = 0 as i32;
    let mut ring_num: i32 = 0 as i32;
    let mut hal: *mut hal_soc = ((hal_soc) as *mut hal_soc);
    {
        ring_type = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = ring_type; let __nv = (__old).wrapping_add(1); ring_type = __nv; __old }; }
            if !(((ring_type) < ((28 as i32)))) { break '__kf_loop_1; }
            let mut srng_config: *mut hal_hw_srng_config = (((((*(hal)).hw_srng_table).wrapping_offset((ring_type) as isize))) as *mut hal_hw_srng_config);
            if ((((((ring_type) == ((8 as i32)))) || (((ring_type) == ((9 as i32)))))) || (((ring_type) == ((10 as i32))))) {
                continue '__kf_loop_1;
            }
            if ((*(srng_config)).lmac_ring) != 0 {
                continue '__kf_loop_1;
            }
            {
                ring_num = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = ring_num; let __nv = (__old).wrapping_add(1); ring_num = __nv; __old }; }
                    if !(((ring_num) < ((((*(srng_config)).max_rings) as i32)))) { break '__kf_loop_2; }
                    hal_set_one_shadow_config(hal_soc, ring_type, ring_num);
                }
            }
        }
    }
    return (0 as u32);
}

// source line 367
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hal_get_shadow_config(mut hal_soc: *mut core::ffi::c_void, mut shadow_config: *mut *mut pld_shadow_reg_v2_cfg, mut num_shadow_registers_configured: *mut i32) {
    let mut hal: *mut hal_soc = ((hal_soc) as *mut hal_soc);
    (*(shadow_config)) = (((&raw mut ((*((((&raw mut (*(hal)).shadow_config)) as *mut hal_shadow_reg_cfg)).wrapping_offset(((0 as i32)) as isize))).v2)) as *mut pld_shadow_reg_v2_cfg);
    (*(num_shadow_registers_configured)) = (*(hal)).num_shadow_registers_configured;
}

// source line 380
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hal_get_shadow_v3_config(mut hal_soc: *mut core::ffi::c_void, mut shadow_config: *mut *mut pld_shadow_reg_v3_cfg, mut num_shadow_registers_configured: *mut i32) {
    let mut hal: *mut hal_soc = ((hal_soc) as *mut hal_soc);
    (*(shadow_config)) = (((&raw mut ((*((((&raw mut (*(hal)).shadow_config)) as *mut hal_shadow_reg_cfg)).wrapping_offset(((0 as i32)) as isize))).v3)) as *mut pld_shadow_reg_v3_cfg);
    (*(num_shadow_registers_configured)) = (*(hal)).num_shadow_registers_configured;
}

// source line 393
unsafe extern "C" fn hal_validate_shadow_register(mut hal: *mut hal_soc, mut destination: *mut u32, mut shadow_address: *mut u32) -> bool {
    let mut index: u32 = 0 as u32;
    let mut shadow_0_offset: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut destination_ba_offset: i32 = 0 as i32;
    '__lbl_error: {
        shadow_0_offset = ((((((*(hal)).dev_base_addr) as *mut u8).wrapping_offset(((1284 as i32)) as isize) as *mut core::ffi::c_void)) as *mut u32);
        destination_ba_offset = ((((((((((destination) as *mut u8)) as usize as isize).wrapping_sub(((((*(hal)).dev_base_addr) as *mut u8)) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as i32);
        index = ((((((((shadow_address) as usize as isize).wrapping_sub((shadow_0_offset) as usize as isize)) / (core::mem::size_of::<u32>().max(1) as isize))) as i64)) as u32);
        if ((index) >= ((((40 as i32)) as u32))) {
            qdf_trace_msg((((63 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: index %x out of bounds\0".as_ptr()) as *const u8), ((b"hal_validate_shadow_register\0".as_ptr()) as *const u8), index);
            break '__lbl_error;
        } else {
            if ((((*((((&raw mut (*(hal)).shadow_config)) as *mut hal_shadow_reg_cfg)).wrapping_offset((index) as isize))).addr) != (((destination_ba_offset) as u32))) {
                qdf_trace_msg((((63 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: sanity check failure, expected %x, found %x\0".as_ptr()) as *const u8), ((b"hal_validate_shadow_register\0".as_ptr()) as *const u8), destination_ba_offset, ((*((((&raw mut (*(hal)).shadow_config)) as *mut hal_shadow_reg_cfg)).wrapping_offset((index) as isize))).addr);
                break '__lbl_error;
            }
        }
        return ((1 as i32)) != 0;
    } // label: error
    qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: baddr %pK, destination %pK, shadow_address %pK s0offset %pK index %x\0".as_ptr()) as *const u8), ((b"hal_validate_shadow_register\0".as_ptr()) as *const u8), (*(hal)).dev_base_addr, destination, shadow_address, shadow_0_offset, index);
    {
        {
        }
    }
    return ((0 as i32)) != 0;
    false
}

// source line 424
unsafe extern "C" fn hal_target_based_configure(mut hal: *mut hal_soc) {
    (*(hal)).init_phase = ((1 as i32)) != 0;
    match (((*(hal)).target_type) as i128) {
        40 => '__kf_sw_1: {
            (*(hal)).use_register_windowing = ((1 as i32)) != 0;
            (*(hal)).static_window_map = ((1 as i32)) != 0;
            hal_wcn7750_attach(hal);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
}

// source line 602
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hal_get_target_type(mut hal_soc_hdl: *mut hal_soc_handle) -> u32 {
    let mut hal_soc: *mut hal_soc = ((hal_soc_hdl) as *mut hal_soc);
    let mut tgt_info: *mut hif_target_info = hif_get_target_info_handle((*(hal_soc)).hif_handle);
    return (*(tgt_info)).target_type;
}

// source line 620
#[inline(always)]
unsafe extern "C" fn hal_is_reg_write_tput_level_high(mut hal: *mut hal_soc) -> bool {
    let mut bw_level: i32 = hif_get_bandwidth_level((*(hal)).hif_handle);
    return ((if ((bw_level) >= ((3 as i32))) { (1 as i32) } else { (0 as i32) })) != 0;
}

// source line 628
#[inline(always)]
unsafe extern "C" fn hal_fill_reg_write_srng_stats(mut srng: *mut hal_srng, mut buf: *mut u8, mut size: u64) -> *mut u8 {
    scnprintf(buf, size, ((b"enq %u deq %u coal %u direct %u\0".as_ptr()) as *const u8), ((*(srng)).wstats).enqueues, ((*(srng)).wstats).dequeues, ((*(srng)).wstats).coalesces, ((*(srng)).wstats).direct);
    return buf;
}

// source line 641
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hal_dump_reg_write_srng_stats(mut hal_soc_hdl: *mut hal_soc_handle) {
    let mut srng: *mut hal_srng = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hal_srng);
    let mut buf: [u8; 100] = core::mem::zeroed::<[u8; 100]>();
    let mut hal: *mut hal_soc = ((hal_soc_hdl) as *mut hal_soc);
    srng = hal_get_srng(hal, (24 as i32));
    __qdf_trace_noop((((70 as i32)) as u32), ((b"SW2TCL1: %s\0".as_ptr()) as *const u8), hal_fill_reg_write_srng_stats(srng, (((&raw mut (buf))) as *mut u8), (100u64)));
    srng = hal_get_srng(hal, (128 as i32));
    __qdf_trace_noop((((70 as i32)) as u32), ((b"WBM2SW0: %s\0".as_ptr()) as *const u8), hal_fill_reg_write_srng_stats(srng, (((&raw mut (buf))) as *mut u8), (100u64)));
    srng = hal_get_srng(hal, (1 as i32));
    __qdf_trace_noop((((70 as i32)) as u32), ((b"REO2SW1: %s\0".as_ptr()) as *const u8), hal_fill_reg_write_srng_stats(srng, (((&raw mut (buf))) as *mut u8), (100u64)));
    srng = hal_get_srng(hal, (2 as i32));
    __qdf_trace_noop((((70 as i32)) as u32), ((b"REO2SW2: %s\0".as_ptr()) as *const u8), hal_fill_reg_write_srng_stats(srng, (((&raw mut (buf))) as *mut u8), (100u64)));
    srng = hal_get_srng(hal, (3 as i32));
    __qdf_trace_noop((((70 as i32)) as u32), ((b"REO2SW3: %s\0".as_ptr()) as *const u8), hal_fill_reg_write_srng_stats(srng, (((&raw mut (buf))) as *mut u8), (100u64)));
}

// source line 668
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hal_dump_reg_write_stats(mut hal_soc_hdl: *mut hal_soc_handle) {
    let mut hist: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut hal: *mut hal_soc = ((hal_soc_hdl) as *mut hal_soc);
    hist = (((&raw mut (((*(hal)).stats).wstats).sched_delay)) as *mut u32);
    __qdf_trace_noop((((70 as i32)) as u32), ((b"wstats: enq %u deq %u coal %u direct %u q_depth %u max_q %u sched-delay hist %u %u %u %u\0".as_ptr()) as *const u8), qdf_atomic_read((((&raw mut (((*(hal)).stats).wstats).enqueues)) as *mut atomic_t)), (((*(hal)).stats).wstats).dequeues, qdf_atomic_read((((&raw mut (((*(hal)).stats).wstats).coalesces)) as *mut atomic_t)), qdf_atomic_read((((&raw mut (((*(hal)).stats).wstats).direct)) as *mut atomic_t)), qdf_atomic_read((((&raw mut (((*(hal)).stats).wstats).q_depth)) as *mut atomic_t)), (((*(hal)).stats).wstats).max_q_depth, (*(hist).wrapping_offset(((0 as i32)) as isize)), (*(hist).wrapping_offset(((1 as i32)) as isize)), (*(hist).wrapping_offset(((2 as i32)) as isize)), (*(hist).wrapping_offset(((3 as i32)) as isize)));
}

// source line 697
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hal_get_reg_write_pending_work(mut hal_soc: *mut core::ffi::c_void) -> i32 {
    let mut hal: *mut hal_soc = ((hal_soc) as *mut hal_soc);
    return qdf_atomic_read((((&raw mut (*(hal)).active_work_cnt)) as *mut atomic_t));
}

// source line 778
#[inline(always)]
unsafe extern "C" fn hal_srng_update_last_hptp(mut srng: *mut hal_srng) {
}

// source line 791
unsafe extern "C" fn hal_process_reg_write_q_elem(mut hal: *mut hal_soc, mut q_elem: *mut hal_reg_write_q_elem) -> u32 {
    let mut srng: *mut hal_srng = (*(q_elem)).srng;
    let mut write_val: u32 = 0 as u32;
    qdf_spin_lock_bh((((&raw mut (*(srng)).lock)) as *mut qdf_spinlock), ((b"hal_process_reg_write_q_elem\0".as_ptr()) as *const u8));
    (*(srng)).reg_write_in_progress = (0 as u8);
    { let __lp = ((&raw mut ((*(srng)).wstats).dequeues)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    if (((*(srng)).ring_dir) == ((0 as u32))) {
        (*(q_elem)).dequeue_val = (((*(srng)).u).src_ring).hp;
        hal_write_address_32_mb(hal, (((((*(srng)).u).src_ring).hp_addr) as *mut core::ffi::c_void), (((*(srng)).u).src_ring).hp, ((0 as i32)) != 0);
        write_val = (((*(srng)).u).src_ring).hp;
    } else {
        (*(q_elem)).dequeue_val = (((*(srng)).u).dst_ring).tp;
        hal_write_address_32_mb(hal, (((((*(srng)).u).dst_ring).tp_addr) as *mut core::ffi::c_void), (((*(srng)).u).dst_ring).tp, ((0 as i32)) != 0);
        write_val = (((*(srng)).u).dst_ring).tp;
    }
    hal_srng_update_last_hptp(srng);
    hal_srng_reg_his_add(srng, write_val);
    (*(q_elem)).valid = (0 as u8);
    (*(srng)).last_dequeue_time = (*(q_elem)).dequeue_time;
    qdf_spin_unlock_bh((((&raw mut (*(srng)).lock)) as *mut qdf_spinlock));
    return write_val;
}

// source line 833
#[inline(always)]
unsafe extern "C" fn hal_reg_write_fill_sched_delay_hist(mut hal: *mut hal_soc, mut delay_us: u64) {
    let mut hist: *mut u32 = (((&raw mut (((*(hal)).stats).wstats).sched_delay)) as *mut u32);
    if ((delay_us) < ((((100 as i32)) as u64))) {
        { let __lp = (((hist).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    } else {
        if ((delay_us) < ((((1000 as i32)) as u64))) {
            { let __lp = (((hist).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        } else {
            if ((delay_us) < ((((5000 as i32)) as u64))) {
                { let __lp = (((hist).wrapping_offset(((2 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            } else {
                { let __lp = (((hist).wrapping_offset(((3 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            }
        }
    }
}

// source line 902
#[inline(always)]
unsafe extern "C" fn hal_reg_write_need_delay(mut elem: *mut hal_reg_write_q_elem) -> bool {
    return ((0 as i32)) != 0;
}

// source line 916
unsafe extern "C" fn hal_reg_write_work(mut arg: *mut core::ffi::c_void) {
    let mut q_depth: i32 = 0 as i32;
    let mut write_val: i32 = 0 as i32;
    let mut hal: *mut hal_soc = ((arg) as *mut hal_soc);
    let mut q_elem: *mut hal_reg_write_q_elem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hal_reg_write_q_elem);
    let mut delta_us: u64 = 0 as u64;
    let mut ring_id: u8 = 0 as u8;
    let mut addr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut num_processed: u32 = (0 as u32);
    let mut retry_count: u8 = (0 as u8);
    q_elem = (((((*(hal)).reg_write_queue).wrapping_offset(((*(hal)).read_idx) as isize))) as *mut hal_reg_write_q_elem);
    (*(q_elem)).work_scheduled_time = qdf_get_log_timestamp();
    (*(q_elem)).cpu_id = qdf_get_cpu();
    {
        {
        }
        core::arch::asm!("dsb ld", options(nostack));
    }
    if (!(((*(q_elem)).valid) != 0)) {
        return;
    }
    q_depth = qdf_atomic_read((((&raw mut (((*(hal)).stats).wstats).q_depth)) as *mut atomic_t));
    if ((((q_depth) as u32)) > ((((*(hal)).stats).wstats).max_q_depth)) {
        (((*(hal)).stats).wstats).max_q_depth = ((q_depth) as u32);
    }
    if (hif_prevent_link_low_power_states((*(hal)).hif_handle)) != 0 {
        { let __lp = ((&raw mut (((*(hal)).stats).wstats).prevent_l1_fails)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        return;
    }
    '__kf_loop_1: while ((1 as i32)) != 0 {
        {
            {
            }
            core::arch::asm!("dsb ld", options(nostack));
        }
        if (!(((*(q_elem)).valid) != 0)) {
            break '__kf_loop_1;
        }
        {
            {
            }
            core::arch::asm!("dsb ld", options(nostack));
        }
        if core::hint::unlikely((((!(!((*(q_elem)).srng).is_null()))) || (((qdf_atomic_read((((&raw mut (*(q_elem)).ring_id)) as *mut atomic_t))) != ((((*((*(q_elem)).srng)).ring_id) as i32)))))) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((70 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: q_elem fields not up to date 0x%x 0x%x\0".as_ptr()) as *const u8), ((b"hal_reg_write_work\0".as_ptr()) as *const u8), (if !((*(q_elem)).srng).is_null() { (((*((*(q_elem)).srng)).ring_id) as i32) } else { (57005 as i32) }), qdf_atomic_read((((&raw mut (*(q_elem)).ring_id)) as *mut atomic_t)));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            if (((({ let __old = retry_count; let __nv = (__old).wrapping_add(1); retry_count = __nv; __old }) as i32)) < ((5 as i32))) {
                qdf_sleep((((1 as i32)) as u32));
                continue '__kf_loop_1;
            }
            {
                {
                    { {
}
_printk(((b"\x013Assertion failed! %s:%s %s:%d\n\0".as_ptr()) as *const u8), ((b"0\0".as_ptr()) as *mut u8), ((b"hal_reg_write_work\0".as_ptr()) as *const u8), ((b"cmn/hal/wifi3.0/hal_srng.c\0".as_ptr()) as *mut u8), (966 as i32)) };
                    dump_stack();
                    {
                        {
                        }
                    }
                }
            }
        }
        (*(q_elem)).dequeue_time = qdf_get_log_timestamp();
        ring_id = (*((*(q_elem)).srng)).ring_id;
        addr = (((*(q_elem)).addr) as *mut u32);
        delta_us = qdf_log_timestamp_to_usecs((((*(q_elem)).dequeue_time).wrapping_sub((*(q_elem)).enqueue_time)));
        hal_reg_write_fill_sched_delay_hist(hal, delta_us);
        { let __lp = ((&raw mut (((*(hal)).stats).wstats).dequeues)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        qdf_atomic_dec((((&raw mut (((*(hal)).stats).wstats).q_depth)) as *mut atomic_t));
        if hal_reg_write_need_delay(q_elem) {
            __qdf_trace_noop((((70 as i32)) as u32), ((b"Delay reg writer for srng 0x%x, addr 0x%pK\0".as_ptr()) as *const u8), (((*((*(q_elem)).srng)).ring_id) as i32), (*(q_elem)).addr);
        }
        write_val = ((hal_process_reg_write_q_elem(hal, q_elem)) as i32);
        __qdf_trace_noop((((70 as i32)) as u32), ((b"read_idx %u srng 0x%x, addr 0x%pK dequeue_val %u sched delay %llu us\0".as_ptr()) as *const u8), (*(hal)).read_idx, ((ring_id) as i32), addr, write_val, delta_us);
        qdf_trace_dp_del_reg_write(ring_id, (*(q_elem)).enqueue_val, (*(q_elem)).dequeue_val, (*(q_elem)).enqueue_time, (*(q_elem)).dequeue_time);
        { let __old = num_processed; let __nv = (__old).wrapping_add(1); num_processed = __nv; __old };
        (*(hal)).read_idx = (((((*(hal)).read_idx).wrapping_add((((1 as i32)) as u32)))) & ((((31 as i32)) as u32)));
        q_elem = (((((*(hal)).reg_write_queue).wrapping_offset(((*(hal)).read_idx) as isize))) as *mut hal_reg_write_q_elem);
        retry_count = (0 as u8);
    }
    hif_allow_link_low_power_states((*(hal)).hif_handle);
    qdf_atomic_sub(((num_processed) as i32), (((&raw mut (*(hal)).active_work_cnt)) as *mut atomic_t));
}

// source line 1013
unsafe extern "C" fn __hal_flush_reg_write_work(mut hal: *mut hal_soc) {
    qdf_flush_work((((&raw mut (*(hal)).reg_write_work)) as *mut __qdf_work_t));
    qdf_disable_work((((&raw mut (*(hal)).reg_write_work)) as *mut __qdf_work_t));
}

// source line 1019
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hal_flush_reg_write_work(mut hal_handle: *mut hal_soc_handle) {
    __hal_flush_reg_write_work(((hal_handle) as *mut hal_soc));
}

// source line 1034
unsafe extern "C" fn hal_reg_write_enqueue(mut hal_soc: *mut hal_soc, mut srng: *mut hal_srng, mut addr: *mut core::ffi::c_void, mut value: u32) {
    let mut q_elem: *mut hal_reg_write_q_elem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hal_reg_write_q_elem);
    let mut write_idx: u32 = 0 as u32;
    if ((*(srng)).reg_write_in_progress) != 0 {
        __qdf_trace_noop((((70 as i32)) as u32), ((b"Already in progress srng ring id 0x%x addr 0x%pK val %u\0".as_ptr()) as *const u8), (((*(srng)).ring_id) as i32), addr, value);
        qdf_atomic_inc((((&raw mut (((*(hal_soc)).stats).wstats).coalesces)) as *mut atomic_t));
        { let __lp = ((&raw mut ((*(srng)).wstats).coalesces)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        return;
    }
    write_idx = ((qdf_atomic_inc_return((((&raw mut (*(hal_soc)).write_idx)) as *mut atomic_t))) as u32);
    write_idx = ((write_idx) & ((((31 as i32)) as u32)));
    q_elem = (((((*(hal_soc)).reg_write_queue).wrapping_offset((write_idx) as isize))) as *mut hal_reg_write_q_elem);
    if ((*(q_elem)).valid) != 0 {
        qdf_trace_msg((((70 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: queue full\0".as_ptr()) as *const u8), ((b"hal_reg_write_enqueue\0".as_ptr()) as *const u8));
        {
            {
            }
        }
        return;
    }
    qdf_atomic_inc((((&raw mut (((*(hal_soc)).stats).wstats).enqueues)) as *mut atomic_t));
    { let __lp = ((&raw mut ((*(srng)).wstats).enqueues)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    qdf_atomic_inc((((&raw mut (((*(hal_soc)).stats).wstats).q_depth)) as *mut atomic_t));
    (*(q_elem)).srng = srng;
    (*(q_elem)).addr = addr;
    qdf_atomic_set((((&raw mut (*(q_elem)).ring_id)) as *mut atomic_t), (((*(srng)).ring_id) as i32));
    (*(q_elem)).enqueue_val = value;
    (*(q_elem)).enqueue_time = qdf_get_log_timestamp();
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    (*(q_elem)).valid = (((1 as i32)) as u8);
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    (*(srng)).reg_write_in_progress = (((1 as i32)) as u8);
    qdf_atomic_inc((((&raw mut (*(hal_soc)).active_work_cnt)) as *mut atomic_t));
    __qdf_trace_noop((((70 as i32)) as u32), ((b"write_idx %u srng ring id 0x%x addr 0x%pK val %u\0".as_ptr()) as *const u8), write_idx, (((*(srng)).ring_id) as i32), addr, value);
    qdf_queue_work((((*(hal_soc)).qdf_dev) as *mut core::ffi::c_void), (*(hal_soc)).reg_write_wq, (((&raw mut (*(hal_soc)).reg_write_work)) as *mut __qdf_work_t));
}

// source line 1112
unsafe extern "C" fn hal_delayed_reg_write_init(mut hal: *mut hal_soc) -> u32 {
    (*(hal)).reg_write_wq = qdf_alloc_high_prior_ordered_workqueue(((b"hal_register_write_wq\0".as_ptr()) as *mut u8));
    qdf_create_work((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (((&raw mut (*(hal)).reg_write_work)) as *mut __qdf_work_t), Some(hal_reg_write_work), ((hal) as *mut core::ffi::c_void));
    (*(hal)).reg_write_queue = ((__qdf_mem_malloc((2048 as u64), ((b"hal_delayed_reg_write_init\0".as_ptr()) as *const u8), (((1118 as i32)) as u32))) as *mut hal_reg_write_q_elem);
    if (!(!((*(hal)).reg_write_queue).is_null())) {
        qdf_trace_msg((((70 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unable to allocate memory\0".as_ptr()) as *const u8), ((b"hal_delayed_reg_write_init\0".as_ptr()) as *const u8));
        {
            {
            }
        }
        return (((2 as i32)) as u32);
    }
    (*(hal)).read_idx = (0 as u32);
    qdf_atomic_set((((&raw mut (*(hal)).write_idx)) as *mut atomic_t), ((1 as i32)).wrapping_neg());
    return (0 as u32);
}

// source line 1140
unsafe extern "C" fn hal_delayed_reg_write_deinit(mut hal: *mut hal_soc) {
    __hal_flush_reg_write_work(hal);
    qdf_flush_workqueue((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (*(hal)).reg_write_wq);
    qdf_destroy_workqueue((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (*(hal)).reg_write_wq);
    __qdf_mem_free((((*(hal)).reg_write_queue) as *mut core::ffi::c_void));
}

// source line 1194
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hal_delayed_reg_write(mut hal_soc: *mut hal_soc, mut srng: *mut hal_srng, mut addr: *mut core::ffi::c_void, mut value: u32) {
    let mut vote_access: u8 = 0 as u8;
    match (((*(srng)).ring_type) as i128) {
        8 | 9 | 10 => '__kf_sw_1: {
            vote_access = hif_get_ep_vote_access((*(hal_soc)).hif_handle, (((1 as i32)) as u8));
            if ((((((vote_access) as i32)) == ((2 as i32)))) || (((((((vote_access) as i32)) == ((1 as i32)))) && ((((1 as i32)) == (pld_get_mhi_state((*((*(hal_soc)).qdf_dev)).dev))))))) {
                hal_write_address_32_mb(hal_soc, addr, value, ((0 as i32)) != 0);
                hal_srng_update_last_hptp(srng);
                hal_srng_reg_his_add(srng, value);
                qdf_atomic_inc((((&raw mut (((*(hal_soc)).stats).wstats).direct)) as *mut atomic_t));
                { let __lp = ((&raw mut ((*(srng)).wstats).direct)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            } else {
                hal_reg_write_enqueue(hal_soc, srng, addr, value);
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            if ((((((((hif_get_ep_vote_access((*(hal_soc)).hif_handle, (0 as u8))) as i32)) == ((2 as i32)))) || ((((hal_is_reg_write_tput_level_high(hal_soc)) as i32)) != 0))) || ((((1 as i32)) == (pld_get_mhi_state((*((*(hal_soc)).qdf_dev)).dev))))) {
                hal_write_address_32_mb(hal_soc, addr, value, ((0 as i32)) != 0);
                hal_srng_reg_his_add(srng, value);
                qdf_atomic_inc((((&raw mut (((*(hal_soc)).stats).wstats).direct)) as *mut atomic_t));
                { let __lp = ((&raw mut ((*(srng)).wstats).direct)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            } else {
                hal_reg_write_enqueue(hal_soc, srng, addr, value);
            }
            break '__kf_sw_1;
        },
    }
}

// source line 1289
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hal_free_srng_history(mut hal: *mut hal_soc) {
}

// source line 1293
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hal_alloc_srng_history(mut hal: *mut hal_soc) -> bool {
    return ((1 as i32)) != 0;
}

// source line 1299
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hal_attach(mut hif_handle: *mut hif_opaque_softc, mut qdf_dev: *mut __qdf_device) -> *mut core::ffi::c_void {
    let mut hal: *mut hal_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hal_soc);
    let mut i: i32 = 0 as i32;
    '__lbl_fail0: {
        '__lbl_fail1: {
            '__lbl_fail2: {
                '__lbl_fail3: {
                    '__lbl_fail4: {
                        hal = ((__qdf_mem_malloc((56072u64), ((b"hal_attach\0".as_ptr()) as *const u8), (((1304 as i32)) as u32))) as *mut hal_soc);
                        if (!(!(hal).is_null())) {
                            qdf_trace_msg((((63 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: hal_soc allocation failed\0".as_ptr()) as *const u8), ((b"hal_attach\0".as_ptr()) as *const u8));
                            break '__lbl_fail0;
                        }
                        (*(hal)).hif_handle = hif_handle;
                        (*(hal)).dev_base_addr = hif_get_dev_ba(hif_handle);
                        (*(hal)).dev_base_addr_ce = hif_get_dev_ba_ce(hif_handle);
                        (*(hal)).dev_base_addr_cmem = hif_get_dev_ba_cmem(hif_handle);
                        (*(hal)).dev_base_addr_pmm = hif_get_dev_ba_pmm(hif_handle);
                        (*(hal)).qdf_dev = qdf_dev;
                        (*(hal)).shadow_rdptr_mem_vaddr = ((__qdf_mem_alloc_consistent(qdf_dev, (((*(qdf_dev)).dev) as *mut core::ffi::c_void), (924 as u64), (((&raw mut (*(hal)).shadow_rdptr_mem_paddr)) as *mut u64), ((b"hal_attach\0".as_ptr()) as *const u8), (((1319 as i32)) as u32))) as *mut u32);
                        if (!(((*(hal)).shadow_rdptr_mem_paddr) != 0)) {
                            qdf_trace_msg((((63 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: hal->shadow_rdptr_mem_paddr allocation failed\0".as_ptr()) as *const u8), ((b"hal_attach\0".as_ptr()) as *const u8));
                            break '__lbl_fail1;
                        }
                        qdf_mem_zero((((*(hal)).shadow_rdptr_mem_vaddr) as *mut core::ffi::c_void), (((924 as u64)) as u32));
                        (*(hal)).shadow_wrptr_mem_vaddr = ((__qdf_mem_alloc_consistent(qdf_dev, (((*(qdf_dev)).dev) as *mut core::ffi::c_void), (192 as u64), (((&raw mut (*(hal)).shadow_wrptr_mem_paddr)) as *mut u64), ((b"hal_attach\0".as_ptr()) as *const u8), (((1332 as i32)) as u32))) as *mut u32);
                        if (!(!((*(hal)).shadow_wrptr_mem_vaddr).is_null())) {
                            qdf_trace_msg((((63 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: hal->shadow_wrptr_mem_vaddr allocation failed\0".as_ptr()) as *const u8), ((b"hal_attach\0".as_ptr()) as *const u8));
                            break '__lbl_fail2;
                        }
                        qdf_mem_zero((((*(hal)).shadow_wrptr_mem_vaddr) as *mut core::ffi::c_void), (((192 as u64)) as u32));
                        if (!(hal_alloc_srng_history(hal))) {
                            break '__lbl_fail2;
                        }
                        {
                            i = (0 as i32);
                            let mut __kf_first_1: bool = true;
                            '__kf_loop_1: loop {
                                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                if !(((i) < ((231 as i32)))) { break '__kf_loop_1; }
                                ((*((((&raw mut (*(hal)).srng_list)) as *mut hal_srng)).wrapping_offset((i) as isize))).initialized = (0 as u8);
                                ((*((((&raw mut (*(hal)).srng_list)) as *mut hal_srng)).wrapping_offset((i) as isize))).ring_id = ((i) as u8);
                            }
                        }
                        qdf_spinlock_create((((&raw mut (*(hal)).register_access_lock)) as *mut qdf_spinlock), ((b"hal_attach\0".as_ptr()) as *const u8), (1350 as i32));
                        (*(hal)).register_window = (0 as u32);
                        (*(hal)).target_type = hal_get_target_type(hal_soc_to_hal_soc_handle(hal));
                        (*(hal)).version = hif_get_soc_version(hif_handle);
                        (*(hal)).ops = ((__qdf_mem_malloc((1912u64), ((b"hal_attach\0".as_ptr()) as *const u8), (((1354 as i32)) as u32))) as *mut hal_hw_txrx_ops);
                        if (!(!((*(hal)).ops).is_null())) {
                            qdf_trace_msg((((70 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unable to allocable memory for HAL ops\0".as_ptr()) as *const u8), ((b"hal_attach\0".as_ptr()) as *const u8));
                            break '__lbl_fail3;
                        }
                        hal_target_based_configure(hal);
                        hal_reg_write_fail_history_init(hal);
                        qdf_minidump_log(((hal) as *mut core::ffi::c_void), (56072u64), ((b"hal_soc\0".as_ptr()) as *const u8));
                        qdf_ssr_driver_dump_register_region(((b"hal_soc\0".as_ptr()) as *mut u8), ((hal) as *mut core::ffi::c_void), (56072u64));
                        qdf_atomic_init((((&raw mut (*(hal)).active_work_cnt)) as *mut atomic_t));
                        if ((hal_delayed_reg_write_init(hal)) != ((0 as u32))) {
                            qdf_trace_msg((((70 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unable to initialize delayed reg write\0".as_ptr()) as *const u8), ((b"hal_attach\0".as_ptr()) as *const u8));
                            break '__lbl_fail4;
                        }
                        hif_rtpm_register((((1 as i32)) as u32), (Option::<unsafe extern "C" fn()>::None));
                        return ((hal) as *mut core::ffi::c_void);
                    } // label: fail4
                    qdf_ssr_driver_dump_unregister_region(((b"hal_soc\0".as_ptr()) as *mut u8));
                    qdf_minidump_remove(((hal) as *mut core::ffi::c_void), (56072u64), ((b"hal_soc\0".as_ptr()) as *const u8));
                    __qdf_mem_free((((*(hal)).ops) as *mut core::ffi::c_void));
                } // label: fail3
                __qdf_mem_free_consistent(qdf_dev, (((*(qdf_dev)).dev) as *mut core::ffi::c_void), (192 as u64), (((*(hal)).shadow_wrptr_mem_vaddr) as *mut core::ffi::c_void), (*(hal)).shadow_wrptr_mem_paddr, (0 as u64));
            } // label: fail2
            __qdf_mem_free_consistent(qdf_dev, (((*(qdf_dev)).dev) as *mut core::ffi::c_void), (924 as u64), (((*(hal)).shadow_rdptr_mem_vaddr) as *mut core::ffi::c_void), (*(hal)).shadow_rdptr_mem_paddr, (0 as u64));
        } // label: fail1
        __qdf_mem_free(((hal) as *mut core::ffi::c_void));
    } // label: fail0
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)
}

// source line 1399
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hal_get_meminfo(mut hal_soc_hdl: *mut hal_soc_handle, mut mem: *mut hal_mem_info) {
    let mut hal: *mut hal_soc = ((hal_soc_hdl) as *mut hal_soc);
    (*(mem)).dev_base_addr = (*(hal)).dev_base_addr;
    (*(mem)).shadow_rdptr_mem_vaddr = (((*(hal)).shadow_rdptr_mem_vaddr) as *mut core::ffi::c_void);
    (*(mem)).shadow_wrptr_mem_vaddr = (((*(hal)).shadow_wrptr_mem_vaddr) as *mut core::ffi::c_void);
    (*(mem)).shadow_rdptr_mem_paddr = (((*(hal)).shadow_rdptr_mem_paddr) as *mut core::ffi::c_void);
    (*(mem)).shadow_wrptr_mem_paddr = (((*(hal)).shadow_wrptr_mem_paddr) as *mut core::ffi::c_void);
    hif_read_phy_mem_base((((((*(hal)).hif_handle) as *mut core::ffi::c_void)) as *mut hif_softc), (((((&raw mut (*(mem)).dev_base_paddr)) as *mut *mut core::ffi::c_void)) as *mut u64));
    (*(mem)).lmac_srng_start_id = (((184 as i32)) as u8);
    return;
}

// source line 1414
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hal_detach(mut hal_soc: *mut core::ffi::c_void) {
    let mut hal: *mut hal_soc = ((hal_soc) as *mut hal_soc);
    hif_rtpm_deregister((((1 as i32)) as u32));
    hal_delayed_reg_write_deinit(hal);
    hal_reo_shared_qaddr_detach(((hal) as *mut hal_soc_handle));
    qdf_ssr_driver_dump_unregister_region(((b"hal_soc\0".as_ptr()) as *mut u8));
    qdf_minidump_remove(((hal) as *mut core::ffi::c_void), (56072u64), ((b"hal_soc\0".as_ptr()) as *const u8));
    __qdf_mem_free((((*(hal)).ops) as *mut core::ffi::c_void));
    hal_free_srng_history(hal);
    __qdf_mem_free_consistent((*(hal)).qdf_dev, (((*((*(hal)).qdf_dev)).dev) as *mut core::ffi::c_void), (924 as u64), (((*(hal)).shadow_rdptr_mem_vaddr) as *mut core::ffi::c_void), (*(hal)).shadow_rdptr_mem_paddr, (0 as u64));
    __qdf_mem_free_consistent((*(hal)).qdf_dev, (((*((*(hal)).qdf_dev)).dev) as *mut core::ffi::c_void), (192 as u64), (((*(hal)).shadow_wrptr_mem_vaddr) as *mut core::ffi::c_void), (*(hal)).shadow_wrptr_mem_paddr, (0 as u64));
    __qdf_mem_free(((hal) as *mut core::ffi::c_void));
    return;
}

// source line 1449
#[inline(always)]
unsafe extern "C" fn hal_ce_dst_setup(mut hal: *mut hal_soc, mut srng: *mut hal_srng, mut ring_num: i32) {
    let mut reg_val: u32 = (0 as u32);
    let mut reg_addr: u32 = 0 as u32;
    let mut ring_config: *mut hal_hw_srng_config = (((((*(hal)).hw_srng_table).wrapping_offset(((9 as i32)) as isize))) as *mut hal_hw_srng_config);
    reg_addr = (((((*((((&raw mut (*(ring_config)).reg_start)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))).wrapping_add(((((ring_num).wrapping_mul((((*((((&raw mut (*(ring_config)).reg_size)) as *mut u16)).wrapping_offset(((0 as i32)) as isize))) as i32)))) as u32)))).wrapping_add((((176 as i32)) as u32)));
    reg_val = hal_read32_mb(hal, reg_addr);
    { let __old = reg_val; let __nv = (__old & ((((!((65535 as i32)))) as u32))); reg_val = __nv; __nv };
    { let __old = reg_val; let __nv = (__old | ((((((((((*(srng)).u).dst_ring).max_buffer_length) as i32)) & ((65535 as i32)))) as u32))); reg_val = __nv; __nv };
    hal_write32_mb(hal, reg_addr, reg_val);
    if ((*(srng)).prefetch_timer) != 0 {
        reg_addr = (((((*((((&raw mut (*(ring_config)).reg_start)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))).wrapping_add(((((ring_num).wrapping_mul((((*((((&raw mut (*(ring_config)).reg_size)) as *mut u16)).wrapping_offset(((0 as i32)) as isize))) as i32)))) as u32)))).wrapping_add((((64 as i32)) as u32)));
        reg_val = hal_read32_mb(hal, reg_addr);
        { let __old = reg_val; let __nv = (__old & ((((!((7 as i32)))) as u32))); reg_val = __nv; __nv };
        { let __old = reg_val; let __nv = (__old | ((*(srng)).prefetch_timer)); reg_val = __nv; __nv };
        hal_write32_mb(hal, reg_addr, reg_val);
        reg_val = hal_read32_mb(hal, reg_addr);
    }
}

// source line 1482
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hal_reo_read_write_ctrl_ix(mut hal_soc_hdl: *mut hal_soc_handle, mut read: bool, mut ix0: *mut u32, mut ix1: *mut u32, mut ix2: *mut u32, mut ix3: *mut u32) {
    let mut reg_offset: u32 = 0 as u32;
    let mut hal: *mut hal_soc = ((hal_soc_hdl) as *mut hal_soc);
    let mut reo_reg_base: u32 = hal_get_reo_reg_base_offset(hal_soc_hdl);
    if read {
        if !(ix0).is_null() {
            reg_offset = ((reo_reg_base).wrapping_add((((4 as i32)) as u32)));
            (*(ix0)) = hal_read32_mb(hal, reg_offset);
        }
        if !(ix1).is_null() {
            reg_offset = ((reo_reg_base).wrapping_add((((8 as i32)) as u32)));
            (*(ix1)) = hal_read32_mb(hal, reg_offset);
        }
        if !(ix2).is_null() {
            reg_offset = ((reo_reg_base).wrapping_add((((12 as i32)) as u32)));
            (*(ix2)) = hal_read32_mb(hal, reg_offset);
        }
        if !(ix3).is_null() {
            reg_offset = ((reo_reg_base).wrapping_add((((16 as i32)) as u32)));
            (*(ix3)) = hal_read32_mb(hal, reg_offset);
        }
    } else {
        if !(ix0).is_null() {
            reg_offset = ((reo_reg_base).wrapping_add((((4 as i32)) as u32)));
            hal_write32_mb_confirm_retry(hal, reg_offset, (*(ix0)), ((1 as i32)) != 0);
        }
        if !(ix1).is_null() {
            reg_offset = ((reo_reg_base).wrapping_add((((8 as i32)) as u32)));
            hal_write32_mb_confirm_retry(hal, reg_offset, (*(ix1)), ((1 as i32)) != 0);
        }
        if !(ix2).is_null() {
            reg_offset = ((reo_reg_base).wrapping_add((((12 as i32)) as u32)));
            hal_write32_mb_confirm_retry(hal, reg_offset, (*(ix2)), ((1 as i32)) != 0);
        }
        if !(ix3).is_null() {
            reg_offset = ((reo_reg_base).wrapping_add((((16 as i32)) as u32)));
            hal_write32_mb_confirm_retry(hal, reg_offset, (*(ix3)), ((1 as i32)) != 0);
        }
    }
}

// source line 1557
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hal_srng_dst_set_hp_paddr_confirm(mut srng: *mut hal_srng, mut paddr: u64) {
    hal_write_address_32_mb((*(srng)).hal_soc, ((((*((((&raw mut (*(srng)).hwreg_base)) as *mut *mut core::ffi::c_void)).wrapping_offset(((0 as i32)) as isize))) as *mut u8).wrapping_offset(((*((((&raw mut (*((*(srng)).hal_soc)).hal_hw_reg_offset)) as *mut i32)).wrapping_offset(((4 as i32)) as isize))) as isize) as *mut core::ffi::c_void), ((((paddr) & ((((4294967295 as u32)) as u64)))) as u32), ((1 as i32)) != 0);
    hal_write_address_32_mb((*(srng)).hal_soc, ((((*((((&raw mut (*(srng)).hwreg_base)) as *mut *mut core::ffi::c_void)).wrapping_offset(((0 as i32)) as isize))) as *mut u8).wrapping_offset(((*((((&raw mut (*((*(srng)).hal_soc)).hal_hw_reg_offset)) as *mut i32)).wrapping_offset(((5 as i32)) as isize))) as isize) as *mut core::ffi::c_void), ((((paddr) >> (((32 as i32)) as u32))) as u32), ((1 as i32)) != 0);
}

// source line 1565
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hal_srng_dst_init_hp(mut hal_soc: *mut hal_soc_handle, mut srng: *mut hal_srng, mut vaddr: *mut u32) {
    let mut reg_offset: u32 = 0 as u32;
    let mut hal: *mut hal_soc = ((hal_soc) as *mut hal_soc);
    if (!(!(srng).is_null())) {
        return;
    }
    (((*(srng)).u).dst_ring).hp_addr = vaddr;
    reg_offset = (((((((((((*((((&raw mut (*(srng)).hwreg_base)) as *mut *mut core::ffi::c_void)).wrapping_offset(((1 as i32)) as isize))) as *mut u8).wrapping_offset(((*((((&raw mut (*((*(srng)).hal_soc)).hal_hw_reg_offset)) as *mut i32)).wrapping_offset(((0 as i32)) as isize))) as isize) as *mut core::ffi::c_void)) as usize as isize).wrapping_sub(((*(hal)).dev_base_addr) as usize as isize))) as i64)) as u32);
    hal_write32_mb_confirm_retry(hal, reg_offset, (((*(srng)).u).dst_ring).cached_hp, ((1 as i32)) != 0);
    if !(vaddr).is_null() {
        (*((((*(srng)).u).dst_ring).hp_addr)) = (((*(srng)).u).dst_ring).cached_hp;
        qdf_trace_msg((((69 as i32)) as u32), (((8 as i32)) as u32), ((b"hp_addr=%pK, cached_hp=%d\0".as_ptr()) as *const u8), (((((*(srng)).u).dst_ring).hp_addr) as *mut core::ffi::c_void), (((*(srng)).u).dst_ring).cached_hp);
    }
}

// source line 1591
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hal_srng_dst_update_hp_addr(mut hal_soc: *mut hal_soc_handle, mut hal_ring_hdl: *mut hal_ring_handle) {
    let mut srng: *mut hal_srng = ((hal_ring_hdl) as *mut hal_srng);
    let mut hw_hp: i32 = 0 as i32;
    let mut hw_tp: i32 = 0 as i32;
    if (!(!(srng).is_null())) {
        return;
    }
    if !((((*(srng)).u).dst_ring).hp_addr).is_null() {
        hal_get_hw_hptp(hal_soc, hal_ring_hdl, (((((&raw mut (hw_hp))) as *mut i32)) as *mut u32), (((((&raw mut (hw_tp))) as *mut i32)) as *mut u32), (((13 as i32)) as u8));
        (*((((*(srng)).u).dst_ring).hp_addr)) = ((hw_hp) as u32);
        qdf_trace_msg((((69 as i32)) as u32), (((8 as i32)) as u32), ((b"hw_hp=%d\0".as_ptr()) as *const u8), hw_hp);
    }
}

// source line 1619
#[inline(always)]
unsafe extern "C" fn hal_srng_hw_init(mut hal: *mut hal_soc, mut srng: *mut hal_srng, mut idle_check: bool, mut idx: u32) {
    if (((*(srng)).ring_dir) == ((0 as u32))) {
        hal_srng_src_hw_init(hal, srng, idle_check, ((idx) as u16));
    } else {
        hal_srng_dst_hw_init(hal, srng, idle_check, ((idx) as u16));
    }
}

// source line 1686
#[inline(always)]
unsafe extern "C" fn hal_srng_set_msi2_params(mut srng: *mut hal_srng, mut ring_params: *mut hal_srng_params) {
}

// source line 1692
#[inline(always)]
unsafe extern "C" fn hal_srng_get_nf_params(mut srng: *mut hal_srng, mut ring_params: *mut hal_srng_params) {
}

// source line 1698
#[inline(always)]
unsafe extern "C" fn hal_srng_set_nf_thresholds(mut srng: *mut hal_srng, mut ring_params: *mut hal_srng_params) {
}

// source line 1719
#[inline(always)]
unsafe extern "C" fn hal_srng_last_desc_cleared_init(mut srng: *mut hal_srng) {
}

// source line 1750
#[inline(always)]
unsafe extern "C" fn hal_srng_update_high_wm_thresholds(mut srng: *mut hal_srng) {
}

// source line 1755
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hal_srng_setup_idx(mut hal_soc: *mut core::ffi::c_void, mut ring_type: i32, mut ring_num: i32, mut mac_id: i32, mut ring_params: *mut hal_srng_params, mut idle_check: bool, mut idx: u32) -> *mut core::ffi::c_void {
    let mut ring_id: i32 = 0 as i32;
    let mut hal: *mut hal_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hal_soc);
    let mut hal_hdl: *mut hal_soc_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hal_soc_handle);
    let mut srng: *mut hal_srng = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hal_srng);
    let mut ring_config: *mut hal_hw_srng_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hal_hw_srng_config);
    let mut dev_base_addr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut i: i32 = 0 as i32;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                hal = ((hal_soc) as *mut hal_soc);
                hal_hdl = ((hal) as *mut hal_soc_handle);
                ring_config = (((((*(hal)).hw_srng_table).wrapping_offset((ring_type) as isize))) as *mut hal_hw_srng_config);
                ring_id = hal_get_srng_ring_id(((hal_soc) as *mut hal_soc), ring_type, ring_num, mac_id);
                if ((ring_id) < ((0 as i32))) {
                    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                }
                __qdf_trace_noop((((70 as i32)) as u32), ((b"mac_id %d ring_id %d\0".as_ptr()) as *const u8), mac_id, ring_id);
                srng = hal_get_srng(((hal_soc) as *mut hal_soc), ring_id);
                if ((*(srng)).initialized) != 0 {
                    __qdf_trace_noop((((70 as i32)) as u32), ((b"Ring (ring_type, ring_num) already initialized\0".as_ptr()) as *const u8));
                    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                }
                hal_srng_reg_his_init(srng);
                dev_base_addr = (*(hal)).dev_base_addr;
                (*(srng)).ring_id = ((ring_id) as u8);
                (*(srng)).ring_type = ((ring_type) as u32);
                (*(srng)).ring_dir = (*(ring_config)).ring_dir;
                (*(srng)).ring_base_paddr = (*(ring_params)).ring_base_paddr;
                (*(srng)).ring_base_vaddr = (((*(ring_params)).ring_base_vaddr) as *mut u32);
                (*(srng)).entry_size = (((*(ring_config)).entry_size) as u32);
                (*(srng)).num_entries = (*(ring_params)).num_entries;
                (*(srng)).ring_size = (((*(srng)).num_entries).wrapping_mul((*(srng)).entry_size));
                (*(srng)).ring_size_mask = (((*(srng)).ring_size).wrapping_sub((((1 as i32)) as u32)));
                (*(srng)).ring_vaddr_end = ((*(srng)).ring_base_vaddr).wrapping_offset(((*(srng)).ring_size) as isize);
                (*(srng)).msi_addr = (*(ring_params)).msi_addr;
                (*(srng)).msi_data = (*(ring_params)).msi_data;
                (*(srng)).intr_timer_thres_us = (*(ring_params)).intr_timer_thres_us;
                (*(srng)).intr_batch_cntr_thres_entries = (*(ring_params)).intr_batch_cntr_thres_entries;
                (*(srng)).pointer_timer_threshold = (*(ring_params)).pointer_timer_threshold;
                (*(srng)).pointer_num_threshold = (*(ring_params)).pointer_num_threshold;
                if (!(idle_check)) {
                    (*(srng)).prefetch_timer = (*(ring_params)).prefetch_timer;
                }
                (*(srng)).hal_soc = ((hal_soc) as *mut hal_soc);
                hal_srng_set_msi2_params(srng, ring_params);
                hal_srng_update_high_wm_thresholds(srng);
                {
                    i = (0 as i32);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
                        (*((((&raw mut (*(srng)).hwreg_base)) as *mut *mut core::ffi::c_void)).wrapping_offset((i) as isize)) = ((((((dev_base_addr) as *mut u8).wrapping_offset(((*((((&raw mut (*(ring_config)).reg_start)) as *mut u32)).wrapping_offset((i) as isize))) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((ring_num).wrapping_mul((((*((((&raw mut (*(ring_config)).reg_size)) as *mut u16)).wrapping_offset((i) as isize))) as i32)))) as isize) as *mut core::ffi::c_void);
                    }
                }
                (*(srng)).flags = (*(ring_params)).flags;
                if ((((*(srng)).flags) & ((((262144 as i32)) as u32)))) != 0 {
                    qdf_nbuf_dma_clean_range((((*(srng)).ring_base_vaddr) as *const core::ffi::c_void), ((((*(srng)).ring_base_vaddr).wrapping_offset(((((*(srng)).entry_size).wrapping_mul((*(srng)).num_entries))) as isize)) as *const core::ffi::c_void));
                    qdf_nbuf_dma_inv_range((((*(srng)).ring_base_vaddr) as *const core::ffi::c_void), ((((*(srng)).ring_base_vaddr).wrapping_offset(((((*(srng)).entry_size).wrapping_mul((*(srng)).num_entries))) as isize)) as *const core::ffi::c_void));
                }
                hal_srng_last_desc_cleared_init(srng);
                if (((*(srng)).ring_dir) == ((0 as u32))) {
                    (((*(srng)).u).src_ring).hp = (0 as u32);
                    (((*(srng)).u).src_ring).reap_hp = (((*(srng)).ring_size).wrapping_sub((*(srng)).entry_size));
                    (((*(srng)).u).src_ring).tp_addr = (((((*(hal)).shadow_rdptr_mem_vaddr).wrapping_offset((ring_id) as isize))) as *mut u32);
                    (((*(srng)).u).src_ring).low_threshold = (((*(ring_params)).low_threshold).wrapping_mul((*(srng)).entry_size));
                    if !((((*(srng)).u).src_ring).tp_addr).is_null() {
                        qdf_mem_zero((((((*(srng)).u).src_ring).tp_addr) as *mut core::ffi::c_void), (((4u64)) as u32));
                    }
                    if ((*(ring_config)).lmac_ring) != 0 {
                        (((*(srng)).u).src_ring).hp_addr = (((((*(hal)).shadow_wrptr_mem_vaddr).wrapping_offset((((ring_id).wrapping_sub((184 as i32)))) as isize))) as *mut u32);
                        { let __lp = ((&raw mut (*(srng)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((2147483648 as u32))); *__lp = __nv; __nv };
                        if !((((*(srng)).u).src_ring).hp_addr).is_null() {
                            qdf_mem_zero((((((*(srng)).u).src_ring).hp_addr) as *mut core::ffi::c_void), (((4u64)) as u32));
                        }
                    } else {
                        if ((((0 as i32)) != 0) || ((((((*(srng)).u).src_ring).hp_addr) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))))) {
                            (((*(srng)).u).src_ring).hp_addr = ((hal_get_window_address(hal, ((((*((((&raw mut (*(srng)).hwreg_base)) as *mut *mut core::ffi::c_void)).wrapping_offset(((1 as i32)) as isize))) as *mut u8).wrapping_offset(((*((((&raw mut (*((*(srng)).hal_soc)).hal_hw_reg_offset)) as *mut i32)).wrapping_offset(((18 as i32)) as isize))) as isize) as *mut core::ffi::c_void))) as *mut u32);
                            {
                                qdf_trace_msg((((63 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Ring (%d, %d) missing shadow config\0".as_ptr()) as *const u8), ((b"hal_srng_setup_idx\0".as_ptr()) as *const u8), ring_type, ring_num);
                            }
                        } else {
                            hal_validate_shadow_register(hal, ((((((*((((&raw mut (*(srng)).hwreg_base)) as *mut *mut core::ffi::c_void)).wrapping_offset(((1 as i32)) as isize))) as *mut u8).wrapping_offset(((*((((&raw mut (*((*(srng)).hal_soc)).hal_hw_reg_offset)) as *mut i32)).wrapping_offset(((18 as i32)) as isize))) as isize) as *mut core::ffi::c_void)) as *mut u32), (((*(srng)).u).src_ring).hp_addr);
                        }
                    }
                } else {
                    hal_srng_set_nf_thresholds(srng, ring_params);
                    (((*(srng)).u).dst_ring).loop_cnt = (((1 as i32)) as u32);
                    (((*(srng)).u).dst_ring).tp = (0 as u32);
                    (((*(srng)).u).dst_ring).hp_addr = (((((*(hal)).shadow_rdptr_mem_vaddr).wrapping_offset((ring_id) as isize))) as *mut u32);
                    if !((((*(srng)).u).dst_ring).hp_addr).is_null() {
                        qdf_mem_zero((((((*(srng)).u).dst_ring).hp_addr) as *mut core::ffi::c_void), (((4u64)) as u32));
                    }
                    if ((*(ring_config)).lmac_ring) != 0 {
                        (((*(srng)).u).dst_ring).tp_addr = (((((*(hal)).shadow_wrptr_mem_vaddr).wrapping_offset((((ring_id).wrapping_sub((184 as i32)))) as isize))) as *mut u32);
                        { let __lp = ((&raw mut (*(srng)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((2147483648 as u32))); *__lp = __nv; __nv };
                        if !((((*(srng)).u).dst_ring).tp_addr).is_null() {
                            qdf_mem_zero((((((*(srng)).u).dst_ring).tp_addr) as *mut core::ffi::c_void), (((4u64)) as u32));
                        }
                    } else {
                        if ((((0 as i32)) != 0) || ((((((*(srng)).u).dst_ring).tp_addr) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))))) {
                            (((*(srng)).u).dst_ring).tp_addr = ((hal_get_window_address(hal, ((((*((((&raw mut (*(srng)).hwreg_base)) as *mut *mut core::ffi::c_void)).wrapping_offset(((1 as i32)) as isize))) as *mut u8).wrapping_offset(((*((((&raw mut (*((*(srng)).hal_soc)).hal_hw_reg_offset)) as *mut i32)).wrapping_offset(((1 as i32)) as isize))) as isize) as *mut core::ffi::c_void))) as *mut u32);
                            {
                                qdf_trace_msg((((63 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Ring (%d, %d) missing shadow config\0".as_ptr()) as *const u8), ((b"hal_srng_setup_idx\0".as_ptr()) as *const u8), ring_type, ring_num);
                            }
                        } else {
                            hal_validate_shadow_register(hal, ((((((*((((&raw mut (*(srng)).hwreg_base)) as *mut *mut core::ffi::c_void)).wrapping_offset(((1 as i32)) as isize))) as *mut u8).wrapping_offset(((*((((&raw mut (*((*(srng)).hal_soc)).hal_hw_reg_offset)) as *mut i32)).wrapping_offset(((1 as i32)) as isize))) as isize) as *mut core::ffi::c_void)) as *mut u32), (((*(srng)).u).dst_ring).tp_addr);
                        }
                    }
                }
                if (!((!(((*(ring_config)).lmac_ring) != 0)))) {
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                if (((((idle_check) as i32)) != 0) && ((idx) != 0)) {
                    if (!(((((*((*(hal)).ops)).hal_tx_ring_halt_get).unwrap_unchecked())(hal_hdl)) != 0)) {
                        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: \nTx ring halt not set:Ring(%d, %d)\0".as_ptr()) as *const u8), ((b"hal_srng_setup_idx\0".as_ptr()) as *const u8), ring_type, ring_num);
                        {
                            {
                                { {
}
_printk(((b"\x013Assertion failed! %s:%s %s:%d\n\0".as_ptr()) as *const u8), ((b"0\0".as_ptr()) as *mut u8), ((b"hal_srng_setup_idx\0".as_ptr()) as *const u8), ((b"cmn/hal/wifi3.0/hal_srng.c\0".as_ptr()) as *mut u8), (1939 as i32)) };
                                dump_stack();
                                {
                                    {
                                    }
                                }
                            }
                        }
                    }
                    hal_srng_hw_init(hal, srng, idle_check, idx);
                    __kforge_lbl = 1; continue '__kforge_sm;
                }
                if (idx) != 0 {
                    (((*((*(hal)).ops)).hal_tx_ring_halt_set).unwrap_unchecked())(hal_hdl);
                    '__kf_loop_2: loop {
                        '__kf_dw_2: {
                            qdf_trace_msg((((70 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Waiting for ring reset\0".as_ptr()) as *const u8), ((b"hal_srng_setup_idx\0".as_ptr()) as *const u8));
                        }
                        if !((!((((*((*(hal)).ops)).hal_tx_ring_halt_poll).unwrap_unchecked())(hal_hdl)))) { break '__kf_loop_2; }
                    }
                }
                hal_srng_hw_init(hal, srng, idle_check, idx);
                if (idx) != 0 {
                    (((*((*(hal)).ops)).hal_tx_ring_halt_reset).unwrap_unchecked())(hal_hdl);
                }
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: ce_setup
            1 => {
                if ((ring_type) == ((9 as i32))) {
                    (((*(srng)).u).dst_ring).max_buffer_length = (*(ring_params)).max_buffer_length;
                    hal_ce_dst_setup(hal, srng, ring_num);
                }
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: __kf_if_end_0
            2 => {
                qdf_spinlock_create((((&raw mut (*(srng)).lock)) as *mut qdf_spinlock), ((b"hal_srng_setup_idx\0".as_ptr()) as *const u8), (1964 as i32));
                (*(srng)).srng_event = (0 as u64);
                (*(srng)).initialized = (((1 as i32)) as u8);
                return ((srng) as *mut core::ffi::c_void);
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)
}

// source line 1994
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hal_srng_setup(mut hal_soc: *mut core::ffi::c_void, mut ring_type: i32, mut ring_num: i32, mut mac_id: i32, mut ring_params: *mut hal_srng_params, mut idle_check: bool) -> *mut core::ffi::c_void {
    return hal_srng_setup_idx(hal_soc, ring_type, ring_num, mac_id, ring_params, idle_check, (0 as u32));
}

// source line 2003
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hal_srng_cleanup(mut hal_soc: *mut core::ffi::c_void, mut hal_ring_hdl: *mut hal_ring_handle, mut umac_reset_inprogress: bool) {
    let mut srng: *mut hal_srng = ((hal_ring_hdl) as *mut hal_srng);
    qdf_spinlock_destroy((((&raw mut (*(srng)).lock)) as *mut qdf_spinlock));
    (*(srng)).initialized = (0 as u8);
    if umac_reset_inprogress {
        hal_srng_hw_disable(((hal_soc) as *mut hal_soc), srng);
    }
}

// source line 2014
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hal_srng_get_entrysize(mut hal_soc: *mut core::ffi::c_void, mut ring_type: i32) -> u32 {
    let mut hal: *mut hal_soc = ((hal_soc) as *mut hal_soc);
    let mut ring_config: *mut hal_hw_srng_config = (((((*(hal)).hw_srng_table).wrapping_offset((ring_type) as isize))) as *mut hal_hw_srng_config);
    return (((((((*(ring_config)).entry_size) as i32)) << (((2 as i32)) as u32))) as u32);
}

// source line 2023
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hal_srng_max_entries(mut hal_soc: *mut core::ffi::c_void, mut ring_type: i32) -> u32 {
    let mut hal: *mut hal_soc = ((hal_soc) as *mut hal_soc);
    let mut ring_config: *mut hal_hw_srng_config = (((((*(hal)).hw_srng_table).wrapping_offset((ring_type) as isize))) as *mut hal_hw_srng_config);
    return { let __a: u32 = (*(ring_config)).max_size; let __b: u32 = (((*(ring_config)).entry_size) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
}

// source line 2033
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hal_srng_get_dir(mut hal_soc: *mut core::ffi::c_void, mut ring_type: i32) -> u32 {
    let mut hal: *mut hal_soc = ((hal_soc) as *mut hal_soc);
    let mut ring_config: *mut hal_hw_srng_config = (((((*(hal)).hw_srng_table).wrapping_offset((ring_type) as isize))) as *mut hal_hw_srng_config);
    return (*(ring_config)).ring_dir;
}

// source line 2042
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hal_srng_dump(mut srng: *mut hal_srng) {
    if (((*(srng)).ring_dir) == ((0 as u32))) {
        __qdf_trace_noop((((70 as i32)) as u32), ((b"=== SRC RING %d ===\0".as_ptr()) as *const u8), (((*(srng)).ring_id) as i32));
        __qdf_trace_noop((((70 as i32)) as u32), ((b"hp %u, reap_hp %u, tp %u, cached tp %u\0".as_ptr()) as *const u8), (((*(srng)).u).src_ring).hp, (((*(srng)).u).src_ring).reap_hp, (*((((*(srng)).u).src_ring).tp_addr)), (((*(srng)).u).src_ring).cached_tp);
    } else {
        __qdf_trace_noop((((70 as i32)) as u32), ((b"=== DST RING %d ===\0".as_ptr()) as *const u8), (((*(srng)).ring_id) as i32));
        __qdf_trace_noop((((70 as i32)) as u32), ((b"tp %u, hp %u, cached tp %u, loop_cnt %u\0".as_ptr()) as *const u8), (((*(srng)).u).dst_ring).tp, (*((((*(srng)).u).dst_ring).hp_addr)), (((*(srng)).u).dst_ring).cached_hp, (((*(srng)).u).dst_ring).loop_cnt);
    }
}

// source line 2061
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hal_get_srng_params(mut hal_soc_hdl: *mut hal_soc_handle, mut hal_ring_hdl: *mut hal_ring_handle, mut ring_params: *mut hal_srng_params) {
    let mut srng: *mut hal_srng = ((hal_ring_hdl) as *mut hal_srng);
    let mut i: i32 = (0 as i32);
    (*(ring_params)).ring_id = (*(srng)).ring_id;
    (*(ring_params)).ring_dir = (*(srng)).ring_dir;
    (*(ring_params)).entry_size = (*(srng)).entry_size;
    (*(ring_params)).ring_base_paddr = (*(srng)).ring_base_paddr;
    (*(ring_params)).ring_base_vaddr = (((*(srng)).ring_base_vaddr) as *mut core::ffi::c_void);
    (*(ring_params)).num_entries = (*(srng)).num_entries;
    (*(ring_params)).msi_addr = (*(srng)).msi_addr;
    (*(ring_params)).msi_data = (*(srng)).msi_data;
    (*(ring_params)).intr_timer_thres_us = (*(srng)).intr_timer_thres_us;
    (*(ring_params)).intr_batch_cntr_thres_entries = (*(srng)).intr_batch_cntr_thres_entries;
    (*(ring_params)).low_threshold = (((*(srng)).u).src_ring).low_threshold;
    (*(ring_params)).flags = (*(srng)).flags;
    (*(ring_params)).ring_id = (*(srng)).ring_id;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
            (*((((&raw mut (*(ring_params)).hwreg_base)) as *mut *mut core::ffi::c_void)).wrapping_offset((i) as isize)) = (*((((&raw mut (*(srng)).hwreg_base)) as *mut *mut core::ffi::c_void)).wrapping_offset((i) as isize));
        }
    }
    hal_srng_get_nf_params(srng, ring_params);
}

// source line 2089
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hal_set_low_threshold(mut hal_ring_hdl: *mut hal_ring_handle, mut low_threshold: u32) {
    let mut srng: *mut hal_srng = ((hal_ring_hdl) as *mut hal_srng);
    (((*(srng)).u).src_ring).low_threshold = ((low_threshold).wrapping_mul((*(srng)).entry_size));
}

// source line 2099
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hal_srng_rtpm_access_end(mut hal_soc_hdl: *mut hal_soc_handle, mut hal_ring_hdl: *mut hal_ring_handle, mut rtpm_id: u32) {
    let mut hal_soc: *mut hal_soc = ((hal_soc_hdl) as *mut hal_soc);
    if core::hint::unlikely((!(!(hal_ring_hdl).is_null()))) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Error: Invalid hal_ring\n\0".as_ptr()) as *const u8), ((b"hal_srng_rtpm_access_end\0".as_ptr()) as *const u8));
        return;
    }
    if ((hif_rtpm_get((0 as u8), rtpm_id)) == ((0 as u32))) {
        if (hif_system_pm_state_check((*(hal_soc)).hif_handle)) != 0 {
            hal_srng_access_end_reap(((hal_soc_hdl) as *mut core::ffi::c_void), hal_ring_hdl);
            hal_srng_set_event(hal_ring_hdl, (((1 as u64)) as i32));
            hal_srng_inc_flush_cnt(hal_ring_hdl);
        } else {
            hal_srng_access_end(((hal_soc_hdl) as *mut core::ffi::c_void), hal_ring_hdl);
        }
        hif_rtpm_put((((4 as i32)) as u8), rtpm_id);
    } else {
        hal_srng_access_end_reap(((hal_soc_hdl) as *mut core::ffi::c_void), hal_ring_hdl);
        hal_srng_set_event(hal_ring_hdl, (((1 as u64)) as i32));
        hal_srng_inc_flush_cnt(hal_ring_hdl);
    }
}

// source line 2131
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hal_set_init_phase(mut soc: *mut hal_soc_handle, mut init_phase: bool) {
    let mut hal_soc: *mut hal_soc = ((soc) as *mut hal_soc);
    (*(hal_soc)).init_phase = init_phase;
}

