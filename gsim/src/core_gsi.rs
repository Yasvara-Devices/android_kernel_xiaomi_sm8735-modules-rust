// ===========================================================================
// LAYER 1: Module Core Logic — gsi
// Source: qcom/opensource/dataipa/drivers/platform/msm/gsi/gsi.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_gsim_t0_init_completion"]
    fn init_completion(x: *mut completion);
    #[link_name = "__kabi_wrap_gsim_t0_trace_gsi_qtimer"]
    fn trace_gsi_qtimer(qtimer: u64, is_ll: bool, evt: u8, ch: u32, msk: u32);
    #[link_name = "__kabi_wrap_gsim_t0_trace_gsi_qtimer_enabled"]
    fn trace_gsi_qtimer_enabled() -> bool;
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static msm_gsi_match: [of_device_id; 2] = unsafe { { let mut __init: [of_device_id; 2] = core::mem::zeroed();
__init[0].compatible[0] = 113u8;
__init[0].compatible[1] = 99u8;
__init[0].compatible[2] = 111u8;
__init[0].compatible[3] = 109u8;
__init[0].compatible[4] = 44u8;
__init[0].compatible[5] = 109u8;
__init[0].compatible[6] = 115u8;
__init[0].compatible[7] = 109u8;
__init[0].compatible[8] = 95u8;
__init[0].compatible[9] = 103u8;
__init[0].compatible[10] = 115u8;
__init[0].compatible[11] = 105u8;
__init } };
    pub static mut running_emulation: bool = false;
    #[unsafe(no_mangle)]
    pub static mut gsi_ctx: *mut gsi_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gsi_ctx);
    pub static mut qcom_va_md_gsi_notif_blk: notifier_block = unsafe { { let mut __init: notifier_block = core::mem::zeroed();
__init.notifier_call = Some(qcom_va_md_gsi_notif_handler);
__init.priority = (((2147483647 as u32)) as i32);
__init } };
    pub static mut msm_gsi_driver: platform_driver = unsafe { { let mut __init: platform_driver = core::mem::zeroed();
__init.probe = Some(msm_gsi_probe);
__init.driver.name = ((b"gsi\0".as_ptr()) as *const u8);
__init.driver.of_match_table = (((&raw const (msm_gsi_match))) as *const of_device_id);
__init } };
    pub static mut pdev: *mut platform_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
}
use __globals::msm_gsi_match;
use __globals::running_emulation;
pub use __globals::gsi_ctx;
use __globals::qcom_va_md_gsi_notif_blk;
use __globals::msm_gsi_driver;
use __globals::pdev;

core::arch::global_asm!(".globl init_module\n.set init_module, gsi_init");
core::arch::global_asm!(".globl cleanup_module\n.set cleanup_module, gsi_exit");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_gsi_ctx: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad gsi_ctx ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_gsi_ring_evt_doorbell_polling_mode: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad gsi_ring_evt_doorbell_polling_mode ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_gsi_complete_clk_grant: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad gsi_complete_clk_grant ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_gsi_map_base: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad gsi_map_base ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_gsi_unmap_base: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad gsi_unmap_base ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_gsi_register_device: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad gsi_register_device ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_gsi_write_device_scratch: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad gsi_write_device_scratch ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_gsi_deregister_device: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad gsi_deregister_device ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_gsi_alloc_evt_ring: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad gsi_alloc_evt_ring ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_gsi_write_evt_ring_scratch: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad gsi_write_evt_ring_scratch ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_gsi_dealloc_evt_ring: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad gsi_dealloc_evt_ring ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_gsi_query_evt_ring_db_addr: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad gsi_query_evt_ring_db_addr ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_gsi_ring_evt_ring_db: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad gsi_ring_evt_ring_db ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_gsi_ring_ch_ring_db: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad gsi_ring_ch_ring_db ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_gsi_reset_evt_ring: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad gsi_reset_evt_ring ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_gsi_get_evt_ring_cfg: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad gsi_get_evt_ring_cfg ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_gsi_set_evt_ring_cfg: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad gsi_set_evt_ring_cfg ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_gsi_alloc_channel: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad gsi_alloc_channel ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_gsi_write_channel_scratch3_reg: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad gsi_write_channel_scratch3_reg ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_gsi_write_channel_scratch2_reg: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad gsi_write_channel_scratch2_reg ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_gsi_status_enabled: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad gsi_status_enabled ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_gsi_write_channel_scratch: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad gsi_write_channel_scratch ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_gsi_write_wdi3_channel_scratch2_reg: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad gsi_write_wdi3_channel_scratch2_reg ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_gsi_read_channel_scratch: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad gsi_read_channel_scratch ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_gsi_read_wdi3_channel_scratch2_reg: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad gsi_read_wdi3_channel_scratch2_reg ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_gsi_update_mhi_channel_scratch: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad gsi_update_mhi_channel_scratch ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_gsi_query_channel_db_addr: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad gsi_query_channel_db_addr ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_gsi_pending_irq_type: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad gsi_pending_irq_type ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_gsi_start_channel: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad gsi_start_channel ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_gsi_dump_ch_info: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad gsi_dump_ch_info ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_gsi_stop_channel: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad gsi_stop_channel ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_gsi_stop_db_channel: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad gsi_stop_db_channel ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_gsi_reset_channel: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad gsi_reset_channel ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_gsi_dealloc_channel: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad gsi_dealloc_channel ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_gsi_query_channel_info: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad gsi_query_channel_info ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_gsi_is_teth_channel_empty: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad gsi_is_teth_channel_empty ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_gsi_is_channel_empty: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad gsi_is_channel_empty ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_gsi_is_event_pending: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad gsi_is_event_pending ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_gsi_queue_xfer: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad gsi_queue_xfer ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_gsi_start_xfer: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad gsi_start_xfer ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_gsi_poll_channel: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad gsi_poll_channel ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_gsi_poll_n_channel: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad gsi_poll_n_channel ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_gsi_config_channel_mode: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad gsi_config_channel_mode ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_gsi_get_channel_cfg: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad gsi_get_channel_cfg ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_gsi_set_channel_cfg: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad gsi_set_channel_cfg ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_gsi_configure_regs: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad gsi_configure_regs ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_gsi_enable_fw: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad gsi_enable_fw ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_gsi_get_inst_ram_offset_and_size: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad gsi_get_inst_ram_offset_and_size ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_gsi_halt_channel_ee: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad gsi_halt_channel_ee ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_gsi_alloc_channel_ee: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad gsi_alloc_channel_ee ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_gsi_enable_flow_control_ee: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad gsi_enable_flow_control_ee ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_gsi_flow_control_ee: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad gsi_flow_control_ee ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_gsi_query_flow_control_state_ee: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad gsi_query_flow_control_state_ee ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_gsi_map_virtual_ch_to_per_ep: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad gsi_map_virtual_ch_to_per_ep ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_gsi_wdi3_write_evt_ring_db: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad gsi_wdi3_write_evt_ring_db ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_gsi_get_refetch_reg: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad gsi_get_refetch_reg ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_gsi_ntn3_client_stats_get: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad gsi_ntn3_client_stats_get ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_gsi_get_drop_stats: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad gsi_get_drop_stats ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_gsi_get_wp: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad gsi_get_wp ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_gsi_wdi3_dump_register: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad gsi_wdi3_dump_register ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_gsi_query_msi_addr: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad gsi_query_msi_addr ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_gsi_query_device_msi_addr: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad gsi_query_device_msi_addr ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_gsi_read_event_ring_wp: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad gsi_read_event_ring_wp ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_gsi_read_event_ring_bp: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad gsi_read_event_ring_bp ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_gsi_get_evt_ring_rp: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad gsi_get_evt_ring_rp ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_gsi_read_chan_ring_rp: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad gsi_read_chan_ring_rp ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_gsi_read_chan_ring_wp: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad gsi_read_chan_ring_wp ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_gsi_read_chan_ring_bp: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad gsi_read_chan_ring_bp ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_gsi_read_chan_ring_re_fetch_wp: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad gsi_read_chan_ring_re_fetch_wp ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_gsi_get_outstanding_buffers: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad gsi_get_outstanding_buffers ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_gsi_get_chan_prot_type: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad gsi_get_chan_prot_type ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_gsi_get_chan_state: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad gsi_get_chan_state ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_gsi_get_chan_poll_mode: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad gsi_get_chan_poll_mode ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_gsi_get_ring_len: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad gsi_get_ring_len ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_gsi_get_chan_props_db_in_bytes: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad gsi_get_chan_props_db_in_bytes ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_gsi_get_peripheral_ee: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad gsi_get_peripheral_ee ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_gsi_get_chan_stop_stm: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad gsi_get_chan_stop_stm ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_gsi_get_evt_ring_re_size: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad gsi_get_evt_ring_re_size ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_gsi_get_evt_ring_len: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad gsi_get_evt_ring_len ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_gsi_update_almst_empty_thrshold: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad gsi_update_almst_empty_thrshold ; .previous");

// source line 92
unsafe extern "C" fn __gsi_config_type_irq(mut ee: i32, mut mask: u32, mut val: u32) {
    let mut curr: u32 = gsihal_read_reg_n((0 as u32), ((ee) as u32));
    gsihal_write_reg_n((0 as u32), ((ee) as u32), ((((curr) & ((!(mask))))) | (((val) & (mask)))));
}

// source line 102
unsafe extern "C" fn __gsi_config_ch_irq(mut ee: i32, mut mask: u32, mut val: u32) {
    let mut curr: u32 = gsihal_read_reg_n((((1 as i32)) as u32), ((ee) as u32));
    gsihal_write_reg_n((((1 as i32)) as u32), ((ee) as u32), ((((curr) & ((!(mask))))) | (((val) & (mask)))));
}

// source line 112
unsafe extern "C" fn __gsi_config_all_ch_irq(mut ee: i32, mut mask: u32, mut val: u32) {
    let mut curr: u32 = 0 as u32;
    let mut k: u32 = 0 as u32;
    let mut max_k: u32 = 0 as u32;
    max_k = gsihal_get_bit_map_array_size();
    {
        k = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = k; let __nv = (__old).wrapping_add(1); k = __nv; __old }; }
            if !(((k) < (max_k))) { break '__kf_loop_1; }
            curr = gsihal_read_reg_nk((((127 as i32)) as u32), ((ee) as u32), k);
            gsihal_write_reg_nk((((127 as i32)) as u32), ((ee) as u32), k, ((((curr) & ((!(mask))))) | (((val) & (mask)))));
        }
    }
}

// source line 126
unsafe extern "C" fn __gsi_config_evt_irq(mut ee: i32, mut mask: u32, mut val: u32) {
    let mut curr: u32 = gsihal_read_reg_n((((2 as i32)) as u32), ((ee) as u32));
    gsihal_write_reg_n((((2 as i32)) as u32), ((ee) as u32), ((((curr) & ((!(mask))))) | (((val) & (mask)))));
}

// source line 136
unsafe extern "C" fn __gsi_config_all_evt_irq(mut ee: i32, mut mask: u32, mut val: u32) {
    let mut curr: u32 = 0 as u32;
    let mut k: u32 = 0 as u32;
    let mut max_k: u32 = 0 as u32;
    max_k = gsihal_get_bit_map_array_size();
    {
        k = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = k; let __nv = (__old).wrapping_add(1); k = __nv; __old }; }
            if !(((k) < (max_k))) { break '__kf_loop_1; }
            curr = gsihal_read_reg_nk((((128 as i32)) as u32), ((ee) as u32), k);
            gsihal_write_reg_nk((((128 as i32)) as u32), ((ee) as u32), k, ((((curr) & ((!(mask))))) | (((val) & (mask)))));
        }
    }
}

// source line 150
unsafe extern "C" fn __gsi_config_ieob_irq(mut ee: i32, mut mask: u32, mut val: u32) {
    let mut curr: u32 = gsihal_read_reg_n((((3 as i32)) as u32), ((ee) as u32));
    gsihal_write_reg_n((((3 as i32)) as u32), ((ee) as u32), ((((curr) & ((!(mask))))) | (((val) & (mask)))));
    {
        {  };
        if !(gsi_ctx).is_null() {
            {
                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d current IEO_IRQ_MSK: 0x%x, change to: 0x%x\n\0".as_ptr()) as *const u8), ((b"__gsi_config_ieob_irq\0".as_ptr()) as *const u8), (160 as i32), curr, ((((curr) & ((!(mask))))) | (((val) & (mask)))));
                }
            }
            {
                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d current IEO_IRQ_MSK: 0x%x, change to: 0x%x\n\0".as_ptr()) as *const u8), ((b"__gsi_config_ieob_irq\0".as_ptr()) as *const u8), (160 as i32), curr, ((((curr) & ((!(mask))))) | (((val) & (mask)))));
                }
            }
        }
    }
}

// source line 163
unsafe extern "C" fn __gsi_config_all_ieob_irq(mut ee: i32, mut mask: u32, mut val: u32) {
    let mut curr: u32 = 0 as u32;
    let mut k: u32 = 0 as u32;
    let mut max_k: u32 = 0 as u32;
    max_k = gsihal_get_bit_map_array_size();
    {
        k = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = k; let __nv = (__old).wrapping_add(1); k = __nv; __old }; }
            if !(((k) < (max_k))) { break '__kf_loop_1; }
            curr = gsihal_read_reg_nk((((132 as i32)) as u32), ((ee) as u32), k);
            gsihal_write_reg_nk((((132 as i32)) as u32), ((ee) as u32), k, ((((curr) & ((!(mask))))) | (((val) & (mask)))));
            {
                {  };
                if !(gsi_ctx).is_null() {
                    {
                        if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d current IEO_IRQ_MSK: 0x%x, change to: 0x%x\n\0".as_ptr()) as *const u8), ((b"__gsi_config_all_ieob_irq\0".as_ptr()) as *const u8), (175 as i32), curr, ((((curr) & ((!(mask))))) | (((val) & (mask)))));
                        }
                    }
                    {
                        if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d current IEO_IRQ_MSK: 0x%x, change to: 0x%x\n\0".as_ptr()) as *const u8), ((b"__gsi_config_all_ieob_irq\0".as_ptr()) as *const u8), (175 as i32), curr, ((((curr) & ((!(mask))))) | (((val) & (mask)))));
                        }
                    }
                }
            }
        }
    }
}

// source line 179
unsafe extern "C" fn __gsi_config_ieob_irq_k(mut ee: i32, mut k: u32, mut mask: u32, mut val: u32) {
    let mut curr: u32 = gsihal_read_reg_nk((((132 as i32)) as u32), ((ee) as u32), k);
    gsihal_write_reg_nk((((132 as i32)) as u32), ((ee) as u32), k, ((((curr) & ((!(mask))))) | (((val) & (mask)))));
    {
        {  };
        if !(gsi_ctx).is_null() {
            {
                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d current IEO_IRQ_MSK: 0x%x, change to: 0x%x\n\0".as_ptr()) as *const u8), ((b"__gsi_config_ieob_irq_k\0".as_ptr()) as *const u8), (188 as i32), curr, ((((curr) & ((!(mask))))) | (((val) & (mask)))));
                }
            }
            {
                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d current IEO_IRQ_MSK: 0x%x, change to: 0x%x\n\0".as_ptr()) as *const u8), ((b"__gsi_config_ieob_irq_k\0".as_ptr()) as *const u8), (188 as i32), curr, ((((curr) & ((!(mask))))) | (((val) & (mask)))));
                }
            }
        }
    }
}

// source line 191
unsafe extern "C" fn __gsi_config_glob_irq(mut ee: i32, mut mask: u32, mut val: u32) {
    let mut curr: u32 = gsihal_read_reg_n((((4 as i32)) as u32), ((ee) as u32));
    gsihal_write_reg_n((((4 as i32)) as u32), ((ee) as u32), ((((curr) & ((!(mask))))) | (((val) & (mask)))));
}

// source line 201
unsafe extern "C" fn __gsi_config_gen_irq(mut ee: i32, mut mask: u32, mut val: u32) {
    let mut curr: u32 = gsihal_read_reg_n((((5 as i32)) as u32), ((ee) as u32));
    gsihal_write_reg_n((((5 as i32)) as u32), ((ee) as u32), ((((curr) & ((!(mask))))) | (((val) & (mask)))));
}

// source line 211
unsafe extern "C" fn gsi_channel_state_change_wait(mut chan_hdl: u64, mut ctx: *mut gsi_chan_ctx, mut tm: u32, mut op: u32) {
    let mut poll_cnt: i32 = 0 as i32;
    let mut gsi_pending_intr: i32 = 0 as i32;
    let mut res: i32 = 0 as i32;
    let mut r#type: gsihal_reg_ctx_type_irq = core::mem::zeroed::<gsihal_reg_ctx_type_irq>();
    let mut ch_k_cntxt_0: gsihal_reg_ch_k_cntxt_0 = core::mem::zeroed::<gsihal_reg_ch_k_cntxt_0>();
    let mut ee: i32 = ((((*(gsi_ctx)).per).ee) as i32);
    let mut curr_state: u32 = (0 as u32);
    let mut stop_in_proc_retry: i32 = (0 as i32);
    let mut stop_retry: i32 = (0 as i32);
    {
        poll_cnt = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = poll_cnt; let __nv = (__old).wrapping_add(1); poll_cnt = __nv; __old }; }
            if !(((poll_cnt) < ((5 as i32)))) { break '__kf_loop_1; }
            res = ((wait_for_completion_timeout((((&raw mut (*(ctx)).compl)) as *mut completion), msecs_to_jiffies(tm))) as i32);
            if ((res) != ((0 as i32))) {
                return;
            }
            gsihal_read_reg_n_fields((((6 as i32)) as u32), ((ee) as u32), (((((&raw mut (r#type))) as *mut gsihal_reg_ctx_type_irq)) as *mut core::ffi::c_void));
            if ((((*(gsi_ctx)).per).ver) >= ((((10 as i32)) as u32))) {
                gsi_pending_intr = ((gsihal_read_reg_nk((((125 as i32)) as u32), ((ee) as u32), gsihal_get_ch_reg_idx(((chan_hdl) as u32)))) as i32);
            } else {
                gsi_pending_intr = ((gsihal_read_reg_n((((7 as i32)) as u32), ((ee) as u32))) as i32);
            }
            if ((((*(gsi_ctx)).per).ver) == ((((1 as i32)) as u32))) {
                gsihal_read_reg_nk_fields((((8 as i32)) as u32), ((ee) as u32), ((chan_hdl) as u32), (((((&raw mut (ch_k_cntxt_0))) as *mut gsihal_reg_ch_k_cntxt_0)) as *mut core::ffi::c_void));
                curr_state = (ch_k_cntxt_0).chstate;
            }
            if ((((r#type).ch_ctrl) != 0) && ((((((gsi_pending_intr) as u32)) & (gsihal_get_ch_reg_mask(((chan_hdl) as u32))))) != 0)) {
                gsihal_read_reg_nk_fields((((8 as i32)) as u32), ((ee) as u32), ((chan_hdl) as u32), (((((&raw mut (ch_k_cntxt_0))) as *mut gsihal_reg_ch_k_cntxt_0)) as *mut core::ffi::c_void));
                curr_state = (ch_k_cntxt_0).chstate;
            }
            if ((op) == ((((1 as i32)) as u32))) {
                if ((((curr_state) == ((((2 as i32)) as u32)))) || (((curr_state) == ((((5 as i32)) as u32))))) {
                    (*(ctx)).state = curr_state;
                    return;
                }
            }
            if ((op) == ((((2 as i32)) as u32))) {
                if ((curr_state) == ((((3 as i32)) as u32))) {
                    { let __old = stop_retry; let __nv = (__old).wrapping_add(1); stop_retry = __nv; __old };
                } else {
                    if ((curr_state) == ((((4 as i32)) as u32))) {
                        { let __old = stop_in_proc_retry; let __nv = (__old).wrapping_add(1); stop_in_proc_retry = __nv; __old };
                    }
                }
            }
            if ((((stop_retry) == ((1 as i32)))) || (((stop_in_proc_retry) == ((1 as i32))))) {
                poll_cnt = (0 as i32);
            }
            if ((stop_retry) == ((4 as i32))) {
                if ((((*(gsi_ctx)).per).ver) >= ((((10 as i32)) as u32))) {
                    gsihal_write_reg_nk((((129 as i32)) as u32), ((ee) as u32), gsihal_get_ch_reg_idx(((chan_hdl) as u32)), ((gsi_pending_intr) as u32));
                } else {
                    gsihal_write_reg_n((((9 as i32)) as u32), ((ee) as u32), ((gsi_pending_intr) as u32));
                }
                (*(ctx)).state = curr_state;
                return;
            }
            if ((stop_in_proc_retry) == ((2 as i32))) {
                (*(ctx)).state = curr_state;
                return;
            }
            {
                {  };
                if !(gsi_ctx).is_null() {
                    {
                        if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d GSI wait on chan_hld=%lu irqtyp=%u state=%u intr=%u\n\0".as_ptr()) as *const u8), ((b"gsi_channel_state_change_wait\0".as_ptr()) as *const u8), (325 as i32), chan_hdl, (r#type).ch_ctrl, (*(ctx)).state, gsi_pending_intr);
                        }
                    }
                    {
                        if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d GSI wait on chan_hld=%lu irqtyp=%u state=%u intr=%u\n\0".as_ptr()) as *const u8), ((b"gsi_channel_state_change_wait\0".as_ptr()) as *const u8), (325 as i32), chan_hdl, (r#type).ch_ctrl, (*(ctx)).state, gsi_pending_intr);
                        }
                    }
                }
            }
        }
    }
    {
        {  };
        if !(gsi_ctx).is_null() {
            {
                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d invalidating the channel state when timeout happens\n\0".as_ptr()) as *const u8), ((b"gsi_channel_state_change_wait\0".as_ptr()) as *const u8), (328 as i32));
                }
            }
            {
                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d invalidating the channel state when timeout happens\n\0".as_ptr()) as *const u8), ((b"gsi_channel_state_change_wait\0".as_ptr()) as *const u8), (328 as i32));
                }
            }
        }
    }
    (*(ctx)).state = curr_state;
}

// source line 332
unsafe extern "C" fn gsi_handle_ch_ctrl(mut ee: i32) {
    let mut ch: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    let mut k: i32 = 0 as i32;
    let mut max_k: i32 = 0 as i32;
    let mut ch_hdl: u32 = 0 as u32;
    let mut ch_k_cntxt_0: gsihal_reg_ch_k_cntxt_0 = core::mem::zeroed::<gsihal_reg_ch_k_cntxt_0>();
    let mut ctx: *mut gsi_chan_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gsi_chan_ctx);
    if ((((*(gsi_ctx)).per).ver) >= ((((10 as i32)) as u32))) {
        max_k = ((gsihal_get_bit_map_array_size()) as i32);
        {
            k = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = k; let __nv = (__old).wrapping_add(1); k = __nv; __old }; }
                if !(((k) < (max_k))) { break '__kf_loop_1; }
                ch = gsihal_read_reg_nk((((125 as i32)) as u32), ((ee) as u32), ((k) as u32));
                gsihal_write_reg_nk((((129 as i32)) as u32), ((ee) as u32), ((k) as u32), ch);
                {
                    {  };
                    if !(gsi_ctx).is_null() {
                        {
                            if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                                ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d ch %x\n\0".as_ptr()) as *const u8), ((b"gsi_handle_ch_ctrl\0".as_ptr()) as *const u8), (346 as i32), ch);
                            }
                        }
                        {
                            if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                                ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d ch %x\n\0".as_ptr()) as *const u8), ((b"gsi_handle_ch_ctrl\0".as_ptr()) as *const u8), (346 as i32), ch);
                            }
                        }
                    }
                }
                {
                    i = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < ((32 as i32)))) { break '__kf_loop_2; }
                        if ((((((((1 as i32)) << ((i) as u32))) as u32)) & (ch))) != 0 {
                            ch_hdl = ((((i).wrapping_add((((32 as i32)).wrapping_mul(k))))) as u32);
                            if ((((ch_hdl) >= ((*(gsi_ctx)).max_ch))) || (((ch_hdl) >= ((((36 as i32)) as u32))))) {
                                {
                                    { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d invalid channel %d\n\0".as_ptr()) as *const u8), ((b"gsi_handle_ch_ctrl\0".as_ptr()) as *const u8), (353 as i32), ch_hdl);
 };
                                    if !(gsi_ctx).is_null() {
                                        {
                                            if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                                                ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d invalid channel %d\n\0".as_ptr()) as *const u8), ((b"gsi_handle_ch_ctrl\0".as_ptr()) as *const u8), (353 as i32), ch_hdl);
                                            }
                                        }
                                        {
                                            if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                                                ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d invalid channel %d\n\0".as_ptr()) as *const u8), ((b"gsi_handle_ch_ctrl\0".as_ptr()) as *const u8), (353 as i32), ch_hdl);
                                            }
                                        }
                                    }
                                }
                                break '__kf_loop_2;
                            }
                            ctx = (((((((&raw mut (*(gsi_ctx)).chan)) as *mut gsi_chan_ctx)).wrapping_offset((ch_hdl) as isize))) as *mut gsi_chan_ctx);
                            gsihal_read_reg_nk_fields((((8 as i32)) as u32), ((ee) as u32), ch_hdl, (((((&raw mut (ch_k_cntxt_0))) as *mut gsihal_reg_ch_k_cntxt_0)) as *mut core::ffi::c_void));
                            (*(ctx)).state = (ch_k_cntxt_0).chstate;
                            {
                                {  };
                                if !(gsi_ctx).is_null() {
                                    {
                                        if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                                            ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d ch %u state updated to %u\n\0".as_ptr()) as *const u8), ((b"gsi_handle_ch_ctrl\0".as_ptr()) as *const u8), (363 as i32), ch_hdl, (*(ctx)).state);
                                        }
                                    }
                                    {
                                        if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                                            ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d ch %u state updated to %u\n\0".as_ptr()) as *const u8), ((b"gsi_handle_ch_ctrl\0".as_ptr()) as *const u8), (363 as i32), ch_hdl, (*(ctx)).state);
                                        }
                                    }
                                }
                            }
                            complete((((&raw mut (*(ctx)).compl)) as *mut completion));
                            { let __lp = ((&raw mut ((*((((&raw mut (*(gsi_ctx)).ch_dbg)) as *mut ch_debug_stats)).wrapping_offset((ch_hdl) as isize))).cmd_completed)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                        }
                    }
                }
            }
        }
    } else {
        ch = gsihal_read_reg_n((((7 as i32)) as u32), ((ee) as u32));
        gsihal_write_reg_n((((9 as i32)) as u32), ((ee) as u32), ch);
        {
            {  };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d ch %x\n\0".as_ptr()) as *const u8), ((b"gsi_handle_ch_ctrl\0".as_ptr()) as *const u8), (373 as i32), ch);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d ch %x\n\0".as_ptr()) as *const u8), ((b"gsi_handle_ch_ctrl\0".as_ptr()) as *const u8), (373 as i32), ch);
                    }
                }
            }
        }
        {
            i = (0 as i32);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((32 as i32)))) { break '__kf_loop_3; }
                if ((((((((1 as i32)) << ((i) as u32))) as u32)) & (ch))) != 0 {
                    if ((((((i) as u32)) >= ((*(gsi_ctx)).max_ch))) || (((i) >= ((36 as i32))))) {
                        {
                            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d invalid channel %d\n\0".as_ptr()) as *const u8), ((b"gsi_handle_ch_ctrl\0".as_ptr()) as *const u8), (378 as i32), i);
 };
                            if !(gsi_ctx).is_null() {
                                {
                                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d invalid channel %d\n\0".as_ptr()) as *const u8), ((b"gsi_handle_ch_ctrl\0".as_ptr()) as *const u8), (378 as i32), i);
                                    }
                                }
                                {
                                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d invalid channel %d\n\0".as_ptr()) as *const u8), ((b"gsi_handle_ch_ctrl\0".as_ptr()) as *const u8), (378 as i32), i);
                                    }
                                }
                            }
                        }
                        break '__kf_loop_3;
                    }
                    ctx = (((((((&raw mut (*(gsi_ctx)).chan)) as *mut gsi_chan_ctx)).wrapping_offset((i) as isize))) as *mut gsi_chan_ctx);
                    gsihal_read_reg_nk_fields((((8 as i32)) as u32), ((ee) as u32), ((i) as u32), (((((&raw mut (ch_k_cntxt_0))) as *mut gsihal_reg_ch_k_cntxt_0)) as *mut core::ffi::c_void));
                    (*(ctx)).state = (ch_k_cntxt_0).chstate;
                    {
                        {  };
                        if !(gsi_ctx).is_null() {
                            {
                                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d ch %u state updated to %u\n\0".as_ptr()) as *const u8), ((b"gsi_handle_ch_ctrl\0".as_ptr()) as *const u8), (388 as i32), i, (*(ctx)).state);
                                }
                            }
                            {
                                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d ch %u state updated to %u\n\0".as_ptr()) as *const u8), ((b"gsi_handle_ch_ctrl\0".as_ptr()) as *const u8), (388 as i32), i, (*(ctx)).state);
                                }
                            }
                        }
                    }
                    complete((((&raw mut (*(ctx)).compl)) as *mut completion));
                    { let __lp = ((&raw mut ((*((((&raw mut (*(gsi_ctx)).ch_dbg)) as *mut ch_debug_stats)).wrapping_offset((i) as isize))).cmd_completed)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                }
            }
        }
    }
}

// source line 396
unsafe extern "C" fn gsi_handle_ev_ctrl(mut ee: i32) {
    let mut ch: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    let mut k: i32 = 0 as i32;
    let mut evt_hdl: u32 = 0 as u32;
    let mut max_k: u32 = 0 as u32;
    let mut ctx: *mut gsi_evt_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gsi_evt_ctx);
    let mut ev_ch_k_cntxt_0: gsihal_reg_ev_ch_k_cntxt_0 = core::mem::zeroed::<gsihal_reg_ev_ch_k_cntxt_0>();
    if ((((*(gsi_ctx)).per).ver) >= ((((10 as i32)) as u32))) {
        max_k = gsihal_get_bit_map_array_size();
        {
            k = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = k; let __nv = (__old).wrapping_add(1); k = __nv; __old }; }
                if !(((((k) as u32)) < (max_k))) { break '__kf_loop_1; }
                ch = gsihal_read_reg_nk((((126 as i32)) as u32), ((ee) as u32), ((k) as u32));
                gsihal_write_reg_nk((((130 as i32)) as u32), ((ee) as u32), ((k) as u32), ch);
                {
                    {  };
                    if !(gsi_ctx).is_null() {
                        {
                            if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                                ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d ev %x\n\0".as_ptr()) as *const u8), ((b"gsi_handle_ev_ctrl\0".as_ptr()) as *const u8), (410 as i32), ch);
                            }
                        }
                        {
                            if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                                ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d ev %x\n\0".as_ptr()) as *const u8), ((b"gsi_handle_ev_ctrl\0".as_ptr()) as *const u8), (410 as i32), ch);
                            }
                        }
                    }
                }
                {
                    i = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < ((32 as i32)))) { break '__kf_loop_2; }
                        if ((((((((1 as i32)) << ((i) as u32))) as u32)) & (ch))) != 0 {
                            evt_hdl = ((((i).wrapping_add((((32 as i32)).wrapping_mul(k))))) as u32);
                            if ((((evt_hdl) >= ((*(gsi_ctx)).max_ev))) || (((evt_hdl) >= ((((31 as i32)) as u32))))) {
                                {
                                    { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d invalid event %d\n\0".as_ptr()) as *const u8), ((b"gsi_handle_ev_ctrl\0".as_ptr()) as *const u8), (417 as i32), evt_hdl);
 };
                                    if !(gsi_ctx).is_null() {
                                        {
                                            if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                                                ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d invalid event %d\n\0".as_ptr()) as *const u8), ((b"gsi_handle_ev_ctrl\0".as_ptr()) as *const u8), (417 as i32), evt_hdl);
                                            }
                                        }
                                        {
                                            if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                                                ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d invalid event %d\n\0".as_ptr()) as *const u8), ((b"gsi_handle_ev_ctrl\0".as_ptr()) as *const u8), (417 as i32), evt_hdl);
                                            }
                                        }
                                    }
                                }
                                break '__kf_loop_2;
                            }
                            ctx = (((((((&raw mut (*(gsi_ctx)).evtr)) as *mut gsi_evt_ctx)).wrapping_offset((evt_hdl) as isize))) as *mut gsi_evt_ctx);
                            gsihal_read_reg_nk_fields((((12 as i32)) as u32), ((ee) as u32), evt_hdl, (((((&raw mut (ev_ch_k_cntxt_0))) as *mut gsihal_reg_ev_ch_k_cntxt_0)) as *mut core::ffi::c_void));
                            (*(ctx)).state = (ev_ch_k_cntxt_0).chstate;
                            {
                                {  };
                                if !(gsi_ctx).is_null() {
                                    {
                                        if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                                            ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d evt %u state updated to %u\n\0".as_ptr()) as *const u8), ((b"gsi_handle_ev_ctrl\0".as_ptr()) as *const u8), (427 as i32), evt_hdl, (*(ctx)).state);
                                        }
                                    }
                                    {
                                        if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                                            ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d evt %u state updated to %u\n\0".as_ptr()) as *const u8), ((b"gsi_handle_ev_ctrl\0".as_ptr()) as *const u8), (427 as i32), evt_hdl, (*(ctx)).state);
                                        }
                                    }
                                }
                            }
                            complete((((&raw mut (*(ctx)).compl)) as *mut completion));
                        }
                    }
                }
            }
        }
    } else {
        ch = gsihal_read_reg_n((((10 as i32)) as u32), ((ee) as u32));
        gsihal_write_reg_n((((11 as i32)) as u32), ((ee) as u32), ch);
        {
            {  };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d ev %x\n\0".as_ptr()) as *const u8), ((b"gsi_handle_ev_ctrl\0".as_ptr()) as *const u8), (436 as i32), ch);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d ev %x\n\0".as_ptr()) as *const u8), ((b"gsi_handle_ev_ctrl\0".as_ptr()) as *const u8), (436 as i32), ch);
                    }
                }
            }
        }
        {
            i = (0 as i32);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((32 as i32)))) { break '__kf_loop_3; }
                if ((((((((1 as i32)) << ((i) as u32))) as u32)) & (ch))) != 0 {
                    if ((((((i) as u32)) >= ((*(gsi_ctx)).max_ev))) || (((i) >= ((31 as i32))))) {
                        {
                            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d invalid event %d\n\0".as_ptr()) as *const u8), ((b"gsi_handle_ev_ctrl\0".as_ptr()) as *const u8), (441 as i32), i);
 };
                            if !(gsi_ctx).is_null() {
                                {
                                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d invalid event %d\n\0".as_ptr()) as *const u8), ((b"gsi_handle_ev_ctrl\0".as_ptr()) as *const u8), (441 as i32), i);
                                    }
                                }
                                {
                                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d invalid event %d\n\0".as_ptr()) as *const u8), ((b"gsi_handle_ev_ctrl\0".as_ptr()) as *const u8), (441 as i32), i);
                                    }
                                }
                            }
                        }
                        break '__kf_loop_3;
                    }
                    ctx = (((((((&raw mut (*(gsi_ctx)).evtr)) as *mut gsi_evt_ctx)).wrapping_offset((i) as isize))) as *mut gsi_evt_ctx);
                    gsihal_read_reg_nk_fields((((12 as i32)) as u32), ((ee) as u32), ((i) as u32), (((((&raw mut (ev_ch_k_cntxt_0))) as *mut gsihal_reg_ev_ch_k_cntxt_0)) as *mut core::ffi::c_void));
                    (*(ctx)).state = (ev_ch_k_cntxt_0).chstate;
                    {
                        {  };
                        if !(gsi_ctx).is_null() {
                            {
                                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d evt %u state updated to %u\n\0".as_ptr()) as *const u8), ((b"gsi_handle_ev_ctrl\0".as_ptr()) as *const u8), (451 as i32), i, (*(ctx)).state);
                                }
                            }
                            {
                                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d evt %u state updated to %u\n\0".as_ptr()) as *const u8), ((b"gsi_handle_ev_ctrl\0".as_ptr()) as *const u8), (451 as i32), i, (*(ctx)).state);
                                }
                            }
                        }
                    }
                    complete((((&raw mut (*(ctx)).compl)) as *mut completion));
                }
            }
        }
    }
}

// source line 458
unsafe extern "C" fn gsi_handle_glob_err(mut err: u32) {
    let mut log: *mut gsi_log_err = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gsi_log_err);
    let mut ch: *mut gsi_chan_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gsi_chan_ctx);
    let mut ev: *mut gsi_evt_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gsi_evt_ctx);
    let mut chan_notify: gsi_chan_err_notify = core::mem::zeroed::<gsi_chan_err_notify>();
    let mut evt_notify: gsi_evt_err_notify = core::mem::zeroed::<gsi_evt_err_notify>();
    let mut per_notify: gsi_per_notify = core::mem::zeroed::<gsi_per_notify>();
    let mut err_type: u32 = 0 as u32;
    let mut ch_k_cntxt_0: gsihal_reg_ch_k_cntxt_0 = core::mem::zeroed::<gsihal_reg_ch_k_cntxt_0>();
    log = (((((&raw mut (err))) as *mut u32)) as *mut gsi_log_err);
    {
        { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d log err_type=%u ee=%u idx=%u\n\0".as_ptr()) as *const u8), ((b"gsi_handle_glob_err\0".as_ptr()) as *const u8), (471 as i32), ((gsi_log_err::__bf_get_err_type(((log) as *const gsi_log_err))) as i32), ((gsi_log_err::__bf_get_ee(((log) as *const gsi_log_err))) as i32), ((gsi_log_err::__bf_get_virt_idx(((log) as *const gsi_log_err))) as i32));
 };
        if !(gsi_ctx).is_null() {
            {
                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d log err_type=%u ee=%u idx=%u\n\0".as_ptr()) as *const u8), ((b"gsi_handle_glob_err\0".as_ptr()) as *const u8), (471 as i32), ((gsi_log_err::__bf_get_err_type(((log) as *const gsi_log_err))) as i32), ((gsi_log_err::__bf_get_ee(((log) as *const gsi_log_err))) as i32), ((gsi_log_err::__bf_get_virt_idx(((log) as *const gsi_log_err))) as i32));
                }
            }
            {
                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d log err_type=%u ee=%u idx=%u\n\0".as_ptr()) as *const u8), ((b"gsi_handle_glob_err\0".as_ptr()) as *const u8), (471 as i32), ((gsi_log_err::__bf_get_err_type(((log) as *const gsi_log_err))) as i32), ((gsi_log_err::__bf_get_ee(((log) as *const gsi_log_err))) as i32), ((gsi_log_err::__bf_get_virt_idx(((log) as *const gsi_log_err))) as i32));
                }
            }
        }
    }
    {
        { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d code=%u arg1=%u arg2=%u arg3=%u\n\0".as_ptr()) as *const u8), ((b"gsi_handle_glob_err\0".as_ptr()) as *const u8), (473 as i32), ((gsi_log_err::__bf_get_code(((log) as *const gsi_log_err))) as i32), ((gsi_log_err::__bf_get_arg1(((log) as *const gsi_log_err))) as i32), ((gsi_log_err::__bf_get_arg2(((log) as *const gsi_log_err))) as i32), ((gsi_log_err::__bf_get_arg3(((log) as *const gsi_log_err))) as i32));
 };
        if !(gsi_ctx).is_null() {
            {
                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d code=%u arg1=%u arg2=%u arg3=%u\n\0".as_ptr()) as *const u8), ((b"gsi_handle_glob_err\0".as_ptr()) as *const u8), (473 as i32), ((gsi_log_err::__bf_get_code(((log) as *const gsi_log_err))) as i32), ((gsi_log_err::__bf_get_arg1(((log) as *const gsi_log_err))) as i32), ((gsi_log_err::__bf_get_arg2(((log) as *const gsi_log_err))) as i32), ((gsi_log_err::__bf_get_arg3(((log) as *const gsi_log_err))) as i32));
                }
            }
            {
                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d code=%u arg1=%u arg2=%u arg3=%u\n\0".as_ptr()) as *const u8), ((b"gsi_handle_glob_err\0".as_ptr()) as *const u8), (473 as i32), ((gsi_log_err::__bf_get_code(((log) as *const gsi_log_err))) as i32), ((gsi_log_err::__bf_get_arg1(((log) as *const gsi_log_err))) as i32), ((gsi_log_err::__bf_get_arg2(((log) as *const gsi_log_err))) as i32), ((gsi_log_err::__bf_get_arg3(((log) as *const gsi_log_err))) as i32));
                }
            }
        }
    }
    err_type = gsi_log_err::__bf_get_err_type(((log) as *const gsi_log_err));
    match ((err_type) as i128) {
        1 => '__kf_sw_1: {
            (per_notify).evt_id = (0 as u32);
            (per_notify).user_data = ((*(gsi_ctx)).per).user_data;
            ((per_notify).data).err_desc = ((((err) & ((((65535 as i32)) as u32)))) as u16);
            ((((*(gsi_ctx)).per).notify_cb).unwrap_unchecked())((((&raw mut (per_notify))) as *mut gsi_per_notify));
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            if ({ let mut __ret_warn_on: i32 = (((!((!(((gsi_log_err::__bf_get_virt_idx(((log) as *const gsi_log_err))) >= ((*(gsi_ctx)).max_ch))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_gsim_gsi_1();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
                {
                    { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d Unexpected ch %d\n\0".as_ptr()) as *const u8), ((b"gsi_handle_glob_err\0".as_ptr()) as *const u8), (490 as i32), ((gsi_log_err::__bf_get_virt_idx(((log) as *const gsi_log_err))) as i32));
 };
                    if !(gsi_ctx).is_null() {
                        {
                            if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                                ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d Unexpected ch %d\n\0".as_ptr()) as *const u8), ((b"gsi_handle_glob_err\0".as_ptr()) as *const u8), (490 as i32), ((gsi_log_err::__bf_get_virt_idx(((log) as *const gsi_log_err))) as i32));
                            }
                        }
                        {
                            if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                                ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d Unexpected ch %d\n\0".as_ptr()) as *const u8), ((b"gsi_handle_glob_err\0".as_ptr()) as *const u8), (490 as i32), ((gsi_log_err::__bf_get_virt_idx(((log) as *const gsi_log_err))) as i32));
                            }
                        }
                    }
                }
                return;
            }
            ch = (((((((&raw mut (*(gsi_ctx)).chan)) as *mut gsi_chan_ctx)).wrapping_offset((gsi_log_err::__bf_get_virt_idx(((log) as *const gsi_log_err))) as isize))) as *mut gsi_chan_ctx);
            (chan_notify).chan_user_data = ((*(ch)).props).chan_user_data;
            (chan_notify).err_desc = ((((err) & ((((65535 as i32)) as u32)))) as u16);
            if ((((gsi_log_err::__bf_get_code(((log) as *const gsi_log_err))) as i32)) == ((1 as i32))) {
                if ((gsi_log_err::__bf_get_ee(((log) as *const gsi_log_err))) != (((*(gsi_ctx)).per).ee)) {
                    {
                        { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d unexpected EE in event %d\n\0".as_ptr()) as *const u8), ((b"gsi_handle_glob_err\0".as_ptr()) as *const u8), (499 as i32), ((gsi_log_err::__bf_get_ee(((log) as *const gsi_log_err))) as i32));
 };
                        if !(gsi_ctx).is_null() {
                            {
                                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d unexpected EE in event %d\n\0".as_ptr()) as *const u8), ((b"gsi_handle_glob_err\0".as_ptr()) as *const u8), (499 as i32), ((gsi_log_err::__bf_get_ee(((log) as *const gsi_log_err))) as i32));
                                }
                            }
                            {
                                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d unexpected EE in event %d\n\0".as_ptr()) as *const u8), ((b"gsi_handle_glob_err\0".as_ptr()) as *const u8), (499 as i32), ((gsi_log_err::__bf_get_ee(((log) as *const gsi_log_err))) as i32));
                                }
                            }
                        }
                    }
                    {
                        __kabi_asm_gsim_gsi_2();
                        {
                            {
                            }
                            core::hint::unreachable_unchecked();
                        }
                    }
                }
                gsihal_read_reg_nk_fields((((8 as i32)) as u32), ((*(gsi_ctx)).per).ee, gsi_log_err::__bf_get_virt_idx(((log) as *const gsi_log_err)), (((((&raw mut (ch_k_cntxt_0))) as *mut gsihal_reg_ch_k_cntxt_0)) as *mut core::ffi::c_void));
                (*(ch)).state = (ch_k_cntxt_0).chstate;
                {
                    {  };
                    if !(gsi_ctx).is_null() {
                        {
                            if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                                ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d ch %u state updated to %u\n\0".as_ptr()) as *const u8), ((b"gsi_handle_glob_err\0".as_ptr()) as *const u8), (507 as i32), ((gsi_log_err::__bf_get_virt_idx(((log) as *const gsi_log_err))) as i32), (*(ch)).state);
                            }
                        }
                        {
                            if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                                ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d ch %u state updated to %u\n\0".as_ptr()) as *const u8), ((b"gsi_handle_glob_err\0".as_ptr()) as *const u8), (507 as i32), ((gsi_log_err::__bf_get_virt_idx(((log) as *const gsi_log_err))) as i32), (*(ch)).state);
                            }
                        }
                    }
                }
                { let __lp = ((&raw mut ((*(ch)).stats).invalid_tre_error)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                if (((*(ch)).state) == ((((15 as i32)) as u32))) {
                    {
                        { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d Unexpected channel state %d\n\0".as_ptr()) as *const u8), ((b"gsi_handle_glob_err\0".as_ptr()) as *const u8), (511 as i32), (*(ch)).state);
 };
                        if !(gsi_ctx).is_null() {
                            {
                                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d Unexpected channel state %d\n\0".as_ptr()) as *const u8), ((b"gsi_handle_glob_err\0".as_ptr()) as *const u8), (511 as i32), (*(ch)).state);
                                }
                            }
                            {
                                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d Unexpected channel state %d\n\0".as_ptr()) as *const u8), ((b"gsi_handle_glob_err\0".as_ptr()) as *const u8), (511 as i32), (*(ch)).state);
                                }
                            }
                        }
                    }
                    {
                        __kabi_asm_gsim_gsi_3();
                        {
                            {
                            }
                            core::hint::unreachable_unchecked();
                        }
                    }
                }
                (chan_notify).evt_id = (0 as u32);
            } else {
                if ((((gsi_log_err::__bf_get_code(((log) as *const gsi_log_err))) as i32)) == ((2 as i32))) {
                    if ((gsi_log_err::__bf_get_ee(((log) as *const gsi_log_err))) != (((*(gsi_ctx)).per).ee)) {
                        {
                            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d unexpected EE in event %d\n\0".as_ptr()) as *const u8), ((b"gsi_handle_glob_err\0".as_ptr()) as *const u8), (517 as i32), ((gsi_log_err::__bf_get_ee(((log) as *const gsi_log_err))) as i32));
 };
                            if !(gsi_ctx).is_null() {
                                {
                                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d unexpected EE in event %d\n\0".as_ptr()) as *const u8), ((b"gsi_handle_glob_err\0".as_ptr()) as *const u8), (517 as i32), ((gsi_log_err::__bf_get_ee(((log) as *const gsi_log_err))) as i32));
                                    }
                                }
                                {
                                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d unexpected EE in event %d\n\0".as_ptr()) as *const u8), ((b"gsi_handle_glob_err\0".as_ptr()) as *const u8), (517 as i32), ((gsi_log_err::__bf_get_ee(((log) as *const gsi_log_err))) as i32));
                                    }
                                }
                            }
                        }
                        {
                            __kabi_asm_gsim_gsi_4();
                            {
                                {
                                }
                                core::hint::unreachable_unchecked();
                            }
                        }
                    }
                    (chan_notify).evt_id = (((2 as i32)) as u32);
                } else {
                    if ((((gsi_log_err::__bf_get_code(((log) as *const gsi_log_err))) as i32)) == ((3 as i32))) {
                        if ((gsi_log_err::__bf_get_ee(((log) as *const gsi_log_err))) != (((*(gsi_ctx)).per).ee)) {
                            {
                                { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d unexpected EE in event %d\n\0".as_ptr()) as *const u8), ((b"gsi_handle_glob_err\0".as_ptr()) as *const u8), (523 as i32), ((gsi_log_err::__bf_get_ee(((log) as *const gsi_log_err))) as i32));
 };
                                if !(gsi_ctx).is_null() {
                                    {
                                        if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                                            ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d unexpected EE in event %d\n\0".as_ptr()) as *const u8), ((b"gsi_handle_glob_err\0".as_ptr()) as *const u8), (523 as i32), ((gsi_log_err::__bf_get_ee(((log) as *const gsi_log_err))) as i32));
                                        }
                                    }
                                    {
                                        if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                                            ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d unexpected EE in event %d\n\0".as_ptr()) as *const u8), ((b"gsi_handle_glob_err\0".as_ptr()) as *const u8), (523 as i32), ((gsi_log_err::__bf_get_ee(((log) as *const gsi_log_err))) as i32));
                                        }
                                    }
                                }
                            }
                            {
                                __kabi_asm_gsim_gsi_5();
                                {
                                    {
                                    }
                                    core::hint::unreachable_unchecked();
                                }
                            }
                        }
                        (chan_notify).evt_id = (((3 as i32)) as u32);
                        complete((((&raw mut (*(ch)).compl)) as *mut completion));
                    } else {
                        if ((((gsi_log_err::__bf_get_code(((log) as *const gsi_log_err))) as i32)) == ((4 as i32))) {
                            (chan_notify).evt_id = (((4 as i32)) as u32);
                        } else {
                            if ((((gsi_log_err::__bf_get_code(((log) as *const gsi_log_err))) as i32)) == ((6 as i32))) {
                                if ((gsi_log_err::__bf_get_ee(((log) as *const gsi_log_err))) != (((*(gsi_ctx)).per).ee)) {
                                    {
                                        { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d unexpected EE in event %d\n\0".as_ptr()) as *const u8), ((b"gsi_handle_glob_err\0".as_ptr()) as *const u8), (533 as i32), ((gsi_log_err::__bf_get_ee(((log) as *const gsi_log_err))) as i32));
 };
                                        if !(gsi_ctx).is_null() {
                                            {
                                                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                                                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d unexpected EE in event %d\n\0".as_ptr()) as *const u8), ((b"gsi_handle_glob_err\0".as_ptr()) as *const u8), (533 as i32), ((gsi_log_err::__bf_get_ee(((log) as *const gsi_log_err))) as i32));
                                                }
                                            }
                                            {
                                                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                                                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d unexpected EE in event %d\n\0".as_ptr()) as *const u8), ((b"gsi_handle_glob_err\0".as_ptr()) as *const u8), (533 as i32), ((gsi_log_err::__bf_get_ee(((log) as *const gsi_log_err))) as i32));
                                                }
                                            }
                                        }
                                    }
                                    {
                                        __kabi_asm_gsim_gsi_6();
                                        {
                                            {
                                            }
                                            core::hint::unreachable_unchecked();
                                        }
                                    }
                                }
                                (chan_notify).evt_id = (((1 as i32)) as u32);
                            } else {
                                if ((((gsi_log_err::__bf_get_code(((log) as *const gsi_log_err))) as i32)) == ((8 as i32))) {
                                    if ((gsi_log_err::__bf_get_ee(((log) as *const gsi_log_err))) != (((*(gsi_ctx)).per).ee)) {
                                        {
                                            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d unexpected EE in event %d\n\0".as_ptr()) as *const u8), ((b"gsi_handle_glob_err\0".as_ptr()) as *const u8), (540 as i32), ((gsi_log_err::__bf_get_ee(((log) as *const gsi_log_err))) as i32));
 };
                                            if !(gsi_ctx).is_null() {
                                                {
                                                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                                                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d unexpected EE in event %d\n\0".as_ptr()) as *const u8), ((b"gsi_handle_glob_err\0".as_ptr()) as *const u8), (540 as i32), ((gsi_log_err::__bf_get_ee(((log) as *const gsi_log_err))) as i32));
                                                    }
                                                }
                                                {
                                                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                                                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d unexpected EE in event %d\n\0".as_ptr()) as *const u8), ((b"gsi_handle_glob_err\0".as_ptr()) as *const u8), (540 as i32), ((gsi_log_err::__bf_get_ee(((log) as *const gsi_log_err))) as i32));
                                                    }
                                                }
                                            }
                                        }
                                        {
                                            __kabi_asm_gsim_gsi_7();
                                            {
                                                {
                                                }
                                                core::hint::unreachable_unchecked();
                                            }
                                        }
                                    }
                                    (chan_notify).evt_id = (((5 as i32)) as u32);
                                } else {
                                    {
                                        { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d unexpected event log code %d\n\0".as_ptr()) as *const u8), ((b"gsi_handle_glob_err\0".as_ptr()) as *const u8), (545 as i32), ((gsi_log_err::__bf_get_code(((log) as *const gsi_log_err))) as i32));
 };
                                        if !(gsi_ctx).is_null() {
                                            {
                                                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                                                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d unexpected event log code %d\n\0".as_ptr()) as *const u8), ((b"gsi_handle_glob_err\0".as_ptr()) as *const u8), (545 as i32), ((gsi_log_err::__bf_get_code(((log) as *const gsi_log_err))) as i32));
                                                }
                                            }
                                            {
                                                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                                                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d unexpected event log code %d\n\0".as_ptr()) as *const u8), ((b"gsi_handle_glob_err\0".as_ptr()) as *const u8), (545 as i32), ((gsi_log_err::__bf_get_code(((log) as *const gsi_log_err))) as i32));
                                                }
                                            }
                                        }
                                    }
                                    {
                                        __kabi_asm_gsim_gsi_8();
                                        {
                                            {
                                            }
                                            core::hint::unreachable_unchecked();
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            ((((*(ch)).props).err_cb).unwrap_unchecked())((((&raw mut (chan_notify))) as *mut gsi_chan_err_notify));
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            if ({ let mut __ret_warn_on: i32 = (((!((!(((gsi_log_err::__bf_get_virt_idx(((log) as *const gsi_log_err))) >= ((*(gsi_ctx)).max_ev))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_gsim_gsi_9();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
                {
                    { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d Unexpected ev %d\n\0".as_ptr()) as *const u8), ((b"gsi_handle_glob_err\0".as_ptr()) as *const u8), (552 as i32), ((gsi_log_err::__bf_get_virt_idx(((log) as *const gsi_log_err))) as i32));
 };
                    if !(gsi_ctx).is_null() {
                        {
                            if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                                ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d Unexpected ev %d\n\0".as_ptr()) as *const u8), ((b"gsi_handle_glob_err\0".as_ptr()) as *const u8), (552 as i32), ((gsi_log_err::__bf_get_virt_idx(((log) as *const gsi_log_err))) as i32));
                            }
                        }
                        {
                            if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                                ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d Unexpected ev %d\n\0".as_ptr()) as *const u8), ((b"gsi_handle_glob_err\0".as_ptr()) as *const u8), (552 as i32), ((gsi_log_err::__bf_get_virt_idx(((log) as *const gsi_log_err))) as i32));
                            }
                        }
                    }
                }
                return;
            }
            ev = (((((((&raw mut (*(gsi_ctx)).evtr)) as *mut gsi_evt_ctx)).wrapping_offset((gsi_log_err::__bf_get_virt_idx(((log) as *const gsi_log_err))) as isize))) as *mut gsi_evt_ctx);
            (evt_notify).user_data = ((*(ev)).props).user_data;
            (evt_notify).err_desc = ((((err) & ((((65535 as i32)) as u32)))) as u16);
            if ((((gsi_log_err::__bf_get_code(((log) as *const gsi_log_err))) as i32)) == ((2 as i32))) {
                if ((gsi_log_err::__bf_get_ee(((log) as *const gsi_log_err))) != (((*(gsi_ctx)).per).ee)) {
                    {
                        { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d unexpected EE in event %d\n\0".as_ptr()) as *const u8), ((b"gsi_handle_glob_err\0".as_ptr()) as *const u8), (561 as i32), ((gsi_log_err::__bf_get_ee(((log) as *const gsi_log_err))) as i32));
 };
                        if !(gsi_ctx).is_null() {
                            {
                                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d unexpected EE in event %d\n\0".as_ptr()) as *const u8), ((b"gsi_handle_glob_err\0".as_ptr()) as *const u8), (561 as i32), ((gsi_log_err::__bf_get_ee(((log) as *const gsi_log_err))) as i32));
                                }
                            }
                            {
                                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d unexpected EE in event %d\n\0".as_ptr()) as *const u8), ((b"gsi_handle_glob_err\0".as_ptr()) as *const u8), (561 as i32), ((gsi_log_err::__bf_get_ee(((log) as *const gsi_log_err))) as i32));
                                }
                            }
                        }
                    }
                    {
                        __kabi_asm_gsim_gsi_10();
                        {
                            {
                            }
                            core::hint::unreachable_unchecked();
                        }
                    }
                }
                (evt_notify).evt_id = (0 as u32);
            } else {
                if ((((gsi_log_err::__bf_get_code(((log) as *const gsi_log_err))) as i32)) == ((3 as i32))) {
                    if ((gsi_log_err::__bf_get_ee(((log) as *const gsi_log_err))) != (((*(gsi_ctx)).per).ee)) {
                        {
                            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d unexpected EE in event %d\n\0".as_ptr()) as *const u8), ((b"gsi_handle_glob_err\0".as_ptr()) as *const u8), (567 as i32), ((gsi_log_err::__bf_get_ee(((log) as *const gsi_log_err))) as i32));
 };
                            if !(gsi_ctx).is_null() {
                                {
                                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d unexpected EE in event %d\n\0".as_ptr()) as *const u8), ((b"gsi_handle_glob_err\0".as_ptr()) as *const u8), (567 as i32), ((gsi_log_err::__bf_get_ee(((log) as *const gsi_log_err))) as i32));
                                    }
                                }
                                {
                                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d unexpected EE in event %d\n\0".as_ptr()) as *const u8), ((b"gsi_handle_glob_err\0".as_ptr()) as *const u8), (567 as i32), ((gsi_log_err::__bf_get_ee(((log) as *const gsi_log_err))) as i32));
                                    }
                                }
                            }
                        }
                        {
                            __kabi_asm_gsim_gsi_11();
                            {
                                {
                                }
                                core::hint::unreachable_unchecked();
                            }
                        }
                    }
                    (evt_notify).evt_id = (((1 as i32)) as u32);
                    complete((((&raw mut (*(ev)).compl)) as *mut completion));
                } else {
                    if ((((gsi_log_err::__bf_get_code(((log) as *const gsi_log_err))) as i32)) == ((4 as i32))) {
                        (evt_notify).evt_id = (((2 as i32)) as u32);
                    } else {
                        if ((((gsi_log_err::__bf_get_code(((log) as *const gsi_log_err))) as i32)) == ((5 as i32))) {
                            if ((gsi_log_err::__bf_get_ee(((log) as *const gsi_log_err))) != (((*(gsi_ctx)).per).ee)) {
                                {
                                    { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d unexpected EE in event %d\n\0".as_ptr()) as *const u8), ((b"gsi_handle_glob_err\0".as_ptr()) as *const u8), (576 as i32), ((gsi_log_err::__bf_get_ee(((log) as *const gsi_log_err))) as i32));
 };
                                    if !(gsi_ctx).is_null() {
                                        {
                                            if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                                                ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d unexpected EE in event %d\n\0".as_ptr()) as *const u8), ((b"gsi_handle_glob_err\0".as_ptr()) as *const u8), (576 as i32), ((gsi_log_err::__bf_get_ee(((log) as *const gsi_log_err))) as i32));
                                            }
                                        }
                                        {
                                            if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                                                ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d unexpected EE in event %d\n\0".as_ptr()) as *const u8), ((b"gsi_handle_glob_err\0".as_ptr()) as *const u8), (576 as i32), ((gsi_log_err::__bf_get_ee(((log) as *const gsi_log_err))) as i32));
                                            }
                                        }
                                    }
                                }
                                {
                                    __kabi_asm_gsim_gsi_12();
                                    {
                                        {
                                        }
                                        core::hint::unreachable_unchecked();
                                    }
                                }
                            }
                            (evt_notify).evt_id = (((3 as i32)) as u32);
                        } else {
                            {
                                { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d unexpected event log code %d\n\0".as_ptr()) as *const u8), ((b"gsi_handle_glob_err\0".as_ptr()) as *const u8), (581 as i32), ((gsi_log_err::__bf_get_code(((log) as *const gsi_log_err))) as i32));
 };
                                if !(gsi_ctx).is_null() {
                                    {
                                        if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                                            ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d unexpected event log code %d\n\0".as_ptr()) as *const u8), ((b"gsi_handle_glob_err\0".as_ptr()) as *const u8), (581 as i32), ((gsi_log_err::__bf_get_code(((log) as *const gsi_log_err))) as i32));
                                        }
                                    }
                                    {
                                        if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                                            ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d unexpected event log code %d\n\0".as_ptr()) as *const u8), ((b"gsi_handle_glob_err\0".as_ptr()) as *const u8), (581 as i32), ((gsi_log_err::__bf_get_code(((log) as *const gsi_log_err))) as i32));
                                        }
                                    }
                                }
                            }
                            {
                                __kabi_asm_gsim_gsi_13();
                                {
                                    {
                                    }
                                    core::hint::unreachable_unchecked();
                                }
                            }
                        }
                    }
                }
            }
            ((((*(ev)).props).err_cb).unwrap_unchecked())((((&raw mut (evt_notify))) as *mut gsi_evt_err_notify));
            break '__kf_sw_1;
        },
        _ => {}
    }
}

// source line 589
unsafe extern "C" fn gsi_handle_gp_int1() {
    complete((((&raw mut (*(gsi_ctx)).gen_ee_cmd_compl)) as *mut completion));
}

// source line 594
unsafe extern "C" fn gsi_handle_glob_ee(mut ee: i32) {
    let mut val: u32 = 0 as u32;
    let mut err: u32 = 0 as u32;
    let mut notify: gsi_per_notify = core::mem::zeroed::<gsi_per_notify>();
    let mut clr: u32 = (((!((0 as i32)))) as u32);
    let mut cntxt_glob_irq_stts: gsihal_reg_cntxt_glob_irq_stts = core::mem::zeroed::<gsihal_reg_cntxt_glob_irq_stts>();
    val = gsihal_read_reg_n_fields((((13 as i32)) as u32), ((ee) as u32), (((((&raw mut (cntxt_glob_irq_stts))) as *mut gsihal_reg_cntxt_glob_irq_stts)) as *mut core::ffi::c_void));
    (notify).user_data = ((*(gsi_ctx)).per).user_data;
    if ((cntxt_glob_irq_stts).error_int) != 0 {
        err = gsihal_read_reg_n((((14 as i32)) as u32), ((ee) as u32));
        if ((((*(gsi_ctx)).per).ver) >= ((((2 as i32)) as u32))) {
            gsihal_write_reg_n((((14 as i32)) as u32), ((ee) as u32), (0 as u32));
        }
        gsihal_write_reg_n((((15 as i32)) as u32), ((ee) as u32), clr);
        gsi_handle_glob_err(err);
    }
    if ((cntxt_glob_irq_stts).gp_int1) != 0 {
        gsi_handle_gp_int1();
    }
    if ((cntxt_glob_irq_stts).gp_int2) != 0 {
        (notify).evt_id = (((2 as i32)) as u32);
        ((((*(gsi_ctx)).per).notify_cb).unwrap_unchecked())((((&raw mut (notify))) as *mut gsi_per_notify));
    }
    if ((cntxt_glob_irq_stts).gp_int3) != 0 {
        (notify).evt_id = (((3 as i32)) as u32);
        ((((*(gsi_ctx)).per).notify_cb).unwrap_unchecked())((((&raw mut (notify))) as *mut gsi_per_notify));
    }
    gsihal_write_reg_n((((16 as i32)) as u32), ((ee) as u32), val);
}

// source line 631
unsafe extern "C" fn gsi_incr_ring_wp(mut ctx: *mut gsi_ring_ctx) {
    { let __lp = ((&raw mut (*(ctx)).wp_local)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(ctx)).elem_sz) as u64)); *__lp = __nv; __nv };
    if (((*(ctx)).wp_local) == ((*(ctx)).end)) {
        (*(ctx)).wp_local = (*(ctx)).base;
    }
}

// source line 638
unsafe extern "C" fn gsi_incr_ring_rp(mut ctx: *mut gsi_ring_ctx) {
    { let __lp = ((&raw mut (*(ctx)).rp_local)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(ctx)).elem_sz) as u64)); *__lp = __nv; __nv };
    if (((*(ctx)).rp_local) == ((*(ctx)).end)) {
        (*(ctx)).rp_local = (*(ctx)).base;
    }
}

// source line 645
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsi_find_idx_from_addr(mut ctx: *mut gsi_ring_ctx, mut addr: u64) -> u16 {
    { let mut __ret_warn_on: i32 = (((!((!(((((addr) < ((*(ctx)).base))) || (((addr) >= ((*(ctx)).end))))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_gsim_gsi_14();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    return (({ let __a: u32 = ((((addr).wrapping_sub((*(ctx)).base))) as u32); let __b: u32 = (((*(ctx)).elem_sz) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u16);
}

// source line 651
unsafe extern "C" fn gsi_get_complete_num(mut ctx: *mut gsi_ring_ctx, mut addr1: u64, mut addr2: u64) -> u16 {
    let mut addr_diff: u32 = 0 as u32;
    {
        {  };
        if !(gsi_ctx).is_null() {
            {
                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d gsi base addr 0x%llx end addr 0x%llx\n\0".as_ptr()) as *const u8), ((b"gsi_get_complete_num\0".as_ptr()) as *const u8), (657 as i32), (*(ctx)).base, (*(ctx)).end);
                }
            }
        }
    }
    if ((((addr1) < ((*(ctx)).base))) || (((addr1) >= ((*(ctx)).end)))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d address = 0x%llx not in range\n\0".as_ptr()) as *const u8), ((b"gsi_get_complete_num\0".as_ptr()) as *const u8), (660 as i32), addr1);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d address = 0x%llx not in range\n\0".as_ptr()) as *const u8), ((b"gsi_get_complete_num\0".as_ptr()) as *const u8), (660 as i32), addr1);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d address = 0x%llx not in range\n\0".as_ptr()) as *const u8), ((b"gsi_get_complete_num\0".as_ptr()) as *const u8), (660 as i32), addr1);
                    }
                }
            }
        }
        {
            __kabi_asm_gsim_gsi_15();
            {
                {
                }
                core::hint::unreachable_unchecked();
            }
        }
    }
    if ((((addr2) < ((*(ctx)).base))) || (((addr2) >= ((*(ctx)).end)))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d address = 0x%llx not in range\n\0".as_ptr()) as *const u8), ((b"gsi_get_complete_num\0".as_ptr()) as *const u8), (665 as i32), addr2);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d address = 0x%llx not in range\n\0".as_ptr()) as *const u8), ((b"gsi_get_complete_num\0".as_ptr()) as *const u8), (665 as i32), addr2);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d address = 0x%llx not in range\n\0".as_ptr()) as *const u8), ((b"gsi_get_complete_num\0".as_ptr()) as *const u8), (665 as i32), addr2);
                    }
                }
            }
        }
        {
            __kabi_asm_gsim_gsi_16();
            {
                {
                }
                core::hint::unreachable_unchecked();
            }
        }
    }
    addr_diff = ((((addr2).wrapping_sub(addr1))) as u32);
    if ((addr1) < (addr2)) {
        return (({ let __a: u32 = addr_diff; let __b: u32 = (((*(ctx)).elem_sz) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u16);
    } else {
        return (({ let __a: u32 = ((addr_diff).wrapping_add((*(ctx)).len)); let __b: u32 = (((*(ctx)).elem_sz) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u16);
    }
    0 as u16
}

// source line 676
unsafe extern "C" fn gsi_process_chan(mut evt: *mut gsi_xfer_compl_evt, mut notify: *mut gsi_chan_xfer_notify, mut callback: bool) {
    let mut ch_id: u32 = 0 as u32;
    let mut ch_ctx: *mut gsi_chan_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gsi_chan_ctx);
    let mut rp_idx: u16 = 0 as u16;
    let mut rp: u64 = 0 as u64;
    ch_id = ((core::ptr::read_unaligned(((&raw mut (*(evt)).chid)) as *const u8)) as u32);
    if ({ let mut __ret_warn_on: i32 = (((!((!(((ch_id) >= ((*(gsi_ctx)).max_ch))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_gsim_gsi_17();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d Unexpected ch %d\n\0".as_ptr()) as *const u8), ((b"gsi_process_chan\0".as_ptr()) as *const u8), (686 as i32), ch_id);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d Unexpected ch %d\n\0".as_ptr()) as *const u8), ((b"gsi_process_chan\0".as_ptr()) as *const u8), (686 as i32), ch_id);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d Unexpected ch %d\n\0".as_ptr()) as *const u8), ((b"gsi_process_chan\0".as_ptr()) as *const u8), (686 as i32), ch_id);
                    }
                }
            }
        }
        return;
    }
    ch_ctx = (((((((&raw mut (*(gsi_ctx)).chan)) as *mut gsi_chan_ctx)).wrapping_offset((ch_id) as isize))) as *mut gsi_chan_ctx);
    if ({ let mut __ret_warn_on: i32 = (((!((!(((((((*(ch_ctx)).props).prot) != ((((2 as i32)) as u32)))) && (((((*(ch_ctx)).props).prot) != ((((5 as i32)) as u32)))))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_gsim_gsi_18();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
        return;
    }
    if ((((core::ptr::read_unaligned(((&raw mut (*(evt)).r#type)) as *const u8)) as i32)) != ((40 as i32))) {
        rp = core::ptr::read_unaligned(((&raw mut (*(evt)).xfer_ptr)) as *const u64);
        if ((((*(ch_ctx)).ring).rp_local) != (rp)) {
            { let __lp = ((&raw mut ((*(ch_ctx)).stats).completed)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((gsi_get_complete_num((((&raw mut (*(ch_ctx)).ring)) as *mut gsi_ring_ctx), ((*(ch_ctx)).ring).rp_local, rp)) as u64)); *__lp = __nv; __nv };
            ((*(ch_ctx)).ring).rp_local = rp;
        }
        if (((!(callback))) || (((((((*(ch_ctx)).props).dir) == ((((1 as i32)) as u32)))) && ((!(((*(ch_ctx)).props).tx_poll)))))) {
            gsi_incr_ring_rp((((&raw mut (*(ch_ctx)).ring)) as *mut gsi_ring_ctx));
        }
        ((*(ch_ctx)).ring).rp = ((*(ch_ctx)).ring).rp_local;
        rp_idx = gsi_find_idx_from_addr((((&raw mut (*(ch_ctx)).ring)) as *mut gsi_ring_ctx), rp);
        (*(notify)).veid = (((16 as i32)) as u8);
    } else {
        rp_idx = ((gsi_xfer_compl_evt::__bf_get_cookie(((evt) as *const gsi_xfer_compl_evt))) as u16);
        (*(notify)).veid = core::ptr::read_unaligned(((&raw mut (*(evt)).veid)) as *const u8);
    }
    { let mut __ret_warn_on: i32 = (((!((!((!(((*((*(ch_ctx)).user_data).wrapping_offset((rp_idx) as isize))).valid))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_gsim_gsi_19();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    (*(notify)).xfer_user_data = ((*((*(ch_ctx)).user_data).wrapping_offset((rp_idx) as isize))).p;
    if (((!(callback))) || (((((((*(ch_ctx)).props).dir) == ((((1 as i32)) as u32)))) && ((!(((*(ch_ctx)).props).tx_poll)))))) {
        { let __lp = ((&raw mut ((*(ch_ctx)).stats).completed)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        ((*((*(ch_ctx)).user_data).wrapping_offset((rp_idx) as isize))).valid = ((0 as i32)) != 0;
    }
    (*(notify)).chan_user_data = ((*(ch_ctx)).props).chan_user_data;
    (*(notify)).evt_id = ((core::ptr::read_unaligned(((&raw mut (*(evt)).code)) as *const u8)) as u32);
    (*(notify)).bytes_xfered = core::ptr::read_unaligned(((&raw mut (*(evt)).len)) as *const u16);
    if callback {
        if (atomic_read((((((&raw mut (*(ch_ctx)).poll_mode)) as *mut atomic_t)) as *const atomic_t))) != 0 {
            {
                { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d Calling client callback in polling mode\n\0".as_ptr()) as *const u8), ((b"gsi_process_chan\0".as_ptr()) as *const u8), (744 as i32));
 };
                if !(gsi_ctx).is_null() {
                    {
                        if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d Calling client callback in polling mode\n\0".as_ptr()) as *const u8), ((b"gsi_process_chan\0".as_ptr()) as *const u8), (744 as i32));
                        }
                    }
                    {
                        if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d Calling client callback in polling mode\n\0".as_ptr()) as *const u8), ((b"gsi_process_chan\0".as_ptr()) as *const u8), (744 as i32));
                        }
                    }
                }
            }
            { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_gsim_gsi_20();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
        }
        ((((*(ch_ctx)).props).xfer_cb).unwrap_unchecked())(notify);
    }
}

// source line 751
unsafe extern "C" fn gsi_process_evt_re(mut ctx: *mut gsi_evt_ctx, mut notify: *mut gsi_chan_xfer_notify, mut callback: bool) {
    let mut evt: *mut gsi_xfer_compl_evt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gsi_xfer_compl_evt);
    let mut ch_ctx: *mut gsi_chan_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gsi_chan_ctx);
    {
        {
        }
        core::arch::asm!("dmb oshld", options(nostack));
    }
    evt = ((((((((*(ctx)).ring).base_va).wrapping_add(((*(ctx)).ring).rp_local))).wrapping_sub(((*(ctx)).ring).base))) as *mut gsi_xfer_compl_evt);
    gsi_process_chan(evt, notify, callback);
    ch_ctx = (((((((&raw mut (*(gsi_ctx)).chan)) as *mut gsi_chan_ctx)).wrapping_offset((core::ptr::read_unaligned(((&raw mut (*(evt)).chid)) as *const u8)) as isize))) as *mut gsi_chan_ctx);
    if (((((callback) as i32)) != 0) && (((((((*(ch_ctx)).props).dir) == ((0 as u32)))) || ((((((*(ch_ctx)).props).tx_poll) as i32)) != 0)))) {
        return;
    }
    gsi_incr_ring_rp((((&raw mut (*(ctx)).ring)) as *mut gsi_ring_ctx));
    gsi_incr_ring_wp((((&raw mut (*(ctx)).ring)) as *mut gsi_ring_ctx));
    { let __lp = ((&raw mut ((*(ctx)).stats).completed)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
}

// source line 779
unsafe extern "C" fn gsi_ring_evt_doorbell(mut ctx: *mut gsi_evt_ctx) {
    let mut val: u32 = 0 as u32;
    ((*(ctx)).ring).wp = ((*(ctx)).ring).wp_local;
    val = ((((((*(ctx)).ring).wp_local) & ((4294967295 as u64)))) as u32);
    gsihal_write_reg_nk((((17 as i32)) as u32), ((*(gsi_ctx)).per).ee, (((*(ctx)).id) as u32), val);
}

// source line 789
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsi_ring_evt_doorbell_polling_mode(mut chan_hdl: u64) {
    let mut ctx: *mut gsi_evt_ctx = ((*((((&raw mut (*(gsi_ctx)).chan)) as *mut gsi_chan_ctx)).wrapping_offset((chan_hdl) as isize))).evtr;
    gsi_ring_evt_doorbell(ctx);
}

// source line 797
unsafe extern "C" fn gsi_ring_chan_doorbell(mut ctx: *mut gsi_chan_ctx) {
    let mut val: u32 = 0 as u32;
    if ((!((*(ctx)).evtr).is_null()) && (((((*(ctx)).props).dir) == ((0 as u32))))) {
        gsi_ring_evt_doorbell((*(ctx)).evtr);
    }
    ((*(ctx)).ring).wp = ((*(ctx)).ring).wp_local;
    val = ((((((*(ctx)).ring).wp_local) & ((4294967295 as u64)))) as u32);
    gsihal_write_reg_nk((((18 as i32)) as u32), ((*(gsi_ctx)).per).ee, ((((*(ctx)).props).ch_id) as u32), val);
}

// source line 816
unsafe extern "C" fn check_channel_polling(mut ctx: *mut gsi_evt_ctx) -> bool {
    return (atomic_read((((((&raw mut (*((*((((&raw mut (*(ctx)).chan)) as *mut *mut gsi_chan_ctx)).wrapping_offset(((0 as i32)) as isize)))).poll_mode)) as *mut atomic_t)) as *const atomic_t))) != 0;
}

// source line 821
unsafe extern "C" fn gsi_handle_ieob(mut ee: i32) {
    let mut ch: u32 = 0 as u32;
    let mut evt_hdl: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    let mut k: i32 = 0 as i32;
    let mut max_k: i32 = 0 as i32;
    let mut rp: u64 = 0 as u64;
    let mut ctx: *mut gsi_evt_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gsi_evt_ctx);
    let mut notify: gsi_chan_xfer_notify = core::mem::zeroed::<gsi_chan_xfer_notify>();
    let mut flags: u64 = 0 as u64;
    let mut cntr: u64 = 0 as u64;
    let mut msk: u32 = 0 as u32;
    let mut empty: bool = false;
    let mut qtimer: u64 = 0 as u64;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                if (!(((((*(gsi_ctx)).per).ver) >= ((((10 as i32)) as u32))))) {
                    __kforge_lbl = 9; continue '__kforge_sm;
                }
                max_k = ((gsihal_get_bit_map_array_size()) as i32);
                k = (0 as i32);
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: __kf_fcond_1
            1 => {
                if (!(((k) < (max_k)))) {
                    __kforge_lbl = 8; continue '__kforge_sm;
                }
                ch = gsihal_read_reg_nk((((131 as i32)) as u32), ((ee) as u32), ((k) as u32));
                msk = gsihal_read_reg_nk((((132 as i32)) as u32), ((ee) as u32), ((k) as u32));
                gsihal_write_reg_nk((((133 as i32)) as u32), ((ee) as u32), ((k) as u32), ((ch) & (msk)));
                if trace_gsi_qtimer_enabled() {
                    qtimer = (0 as u64);
                    qtimer = arch_timer_read_cntpct_el0();
                    trace_gsi_qtimer(qtimer, ((0 as i32)) != 0, (0 as u8), ch, msk);
                }
                i = (0 as i32);
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: __kf_fcond_2
            2 => {
                if (!(((i) < ((32 as i32))))) {
                    __kforge_lbl = 6; continue '__kforge_sm;
                }
                if (!(((((((((((1 as i32)) << ((i) as u32))) as u32)) & (ch))) & (msk))) != 0)) {
                    __kforge_lbl = 4; continue '__kforge_sm;
                }
                evt_hdl = ((((i).wrapping_add((((32 as i32)).wrapping_mul(k))))) as u32);
                if ((((evt_hdl) >= ((*(gsi_ctx)).max_ev))) || (((evt_hdl) >= ((((31 as i32)) as u32))))) {
                    {
                        { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d invalid event %d\n\0".as_ptr()) as *const u8), ((b"gsi_handle_ieob\0".as_ptr()) as *const u8), (855 as i32), evt_hdl);
 };
                        if !(gsi_ctx).is_null() {
                            {
                                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d invalid event %d\n\0".as_ptr()) as *const u8), ((b"gsi_handle_ieob\0".as_ptr()) as *const u8), (855 as i32), evt_hdl);
                                }
                            }
                            {
                                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d invalid event %d\n\0".as_ptr()) as *const u8), ((b"gsi_handle_ieob\0".as_ptr()) as *const u8), (855 as i32), evt_hdl);
                                }
                            }
                        }
                    }
                    __kforge_lbl = 6; continue '__kforge_sm;
                }
                ctx = (((((((&raw mut (*(gsi_ctx)).evtr)) as *mut gsi_evt_ctx)).wrapping_offset((evt_hdl) as isize))) as *mut gsi_evt_ctx);
                if ((((*(ctx)).props).intr) == ((0 as u32))) {
                    __kforge_lbl = 5; continue '__kforge_sm;
                }
                if ((((*(ctx)).props).intf) != ((((2 as i32)) as u32))) {
                    {
                        { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d Unexpected irq intf %d\n\0".as_ptr()) as *const u8), ((b"gsi_handle_ieob\0".as_ptr()) as *const u8), (870 as i32), ((*(ctx)).props).intf);
 };
                        if !(gsi_ctx).is_null() {
                            {
                                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d Unexpected irq intf %d\n\0".as_ptr()) as *const u8), ((b"gsi_handle_ieob\0".as_ptr()) as *const u8), (870 as i32), ((*(ctx)).props).intf);
                                }
                            }
                            {
                                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d Unexpected irq intf %d\n\0".as_ptr()) as *const u8), ((b"gsi_handle_ieob\0".as_ptr()) as *const u8), (870 as i32), ((*(ctx)).props).intf);
                                }
                            }
                        }
                    }
                    {
                        __kabi_asm_gsim_gsi_21();
                        {
                            {
                            }
                            core::hint::unreachable_unchecked();
                        }
                    }
                }
                {
                    {
                        (1 as i32);
                        flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut ((*(ctx)).ring).slock)) as *mut spinlock)));
                    }
                    {
                    }
                    {
                    }
                }
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: check_again_v3_0
            3 => {
                cntr = (0 as u64);
                empty = ((1 as i32)) != 0;
                rp = ((((*(ctx)).props).gsi_read_event_ring_rp).unwrap_unchecked())((((&raw mut (*(ctx)).props)) as *mut gsi_evt_ring_props), (*(ctx)).id, ee);
                { let __old = rp; let __nv = (__old | (((((*(ctx)).ring).rp) & ((18446744069414584320 as u64))))); rp = __nv; __nv };
                ((*(ctx)).ring).rp = rp;
                '__kf_loop_1: while ((((*(ctx)).ring).rp_local) != (rp)) {
                    { let __old = cntr; let __nv = (__old).wrapping_add(1); cntr = __nv; __nv };
                    if check_channel_polling(ctx) {
                        cntr = (0 as u64);
                        break '__kf_loop_1;
                    }
                    gsi_process_evt_re(ctx, (((&raw mut (notify))) as *mut gsi_chan_xfer_notify), ((1 as i32)) != 0);
                    empty = ((0 as i32)) != 0;
                }
                if (!(empty)) {
                    gsi_ring_evt_doorbell(ctx);
                }
                if ((cntr) != ((0 as u64))) {
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                spin_unlock_irqrestore((((&raw mut ((*(ctx)).ring).slock)) as *mut spinlock), flags);
                __kforge_lbl = 4;
                continue '__kforge_sm;
            }
            // label: __kf_if_end_3
            4 => {
                __kforge_lbl = 5;
                continue '__kforge_sm;
            }
            // label: __kf_fstep_2
            5 => {
                { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
                __kforge_lbl = 2; continue '__kforge_sm;
                __kforge_lbl = 6;
                continue '__kforge_sm;
            }
            // label: __kf_fend_2
            6 => {
                __kforge_lbl = 7;
                continue '__kforge_sm;
            }
            // label: __kf_fstep_1
            7 => {
                { let __old = k; let __nv = (__old).wrapping_add(1); k = __nv; __old };
                __kforge_lbl = 1; continue '__kforge_sm;
                __kforge_lbl = 8;
                continue '__kforge_sm;
            }
            // label: __kf_fend_1
            8 => {
                __kforge_lbl = 15; continue '__kforge_sm;
                __kforge_lbl = 9;
                continue '__kforge_sm;
            }
            // label: __kf_if_else_0
            9 => {
                ch = gsihal_read_reg_n((((19 as i32)) as u32), ((ee) as u32));
                msk = gsihal_read_reg_n((((3 as i32)) as u32), ((ee) as u32));
                gsihal_write_reg_n((((20 as i32)) as u32), ((ee) as u32), ((ch) & (msk)));
                i = (0 as i32);
                __kforge_lbl = 10;
                continue '__kforge_sm;
            }
            // label: __kf_fcond_4
            10 => {
                if (!(((i) < ((32 as i32))))) {
                    __kforge_lbl = 14; continue '__kforge_sm;
                }
                if (!(((((((((((1 as i32)) << ((i) as u32))) as u32)) & (ch))) & (msk))) != 0)) {
                    __kforge_lbl = 12; continue '__kforge_sm;
                }
                if ((((((i) as u32)) >= ((*(gsi_ctx)).max_ev))) || (((i) >= ((31 as i32))))) {
                    {
                        { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d invalid event %d\n\0".as_ptr()) as *const u8), ((b"gsi_handle_ieob\0".as_ptr()) as *const u8), (911 as i32), i);
 };
                        if !(gsi_ctx).is_null() {
                            {
                                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d invalid event %d\n\0".as_ptr()) as *const u8), ((b"gsi_handle_ieob\0".as_ptr()) as *const u8), (911 as i32), i);
                                }
                            }
                            {
                                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d invalid event %d\n\0".as_ptr()) as *const u8), ((b"gsi_handle_ieob\0".as_ptr()) as *const u8), (911 as i32), i);
                                }
                            }
                        }
                    }
                    __kforge_lbl = 14; continue '__kforge_sm;
                }
                ctx = (((((((&raw mut (*(gsi_ctx)).evtr)) as *mut gsi_evt_ctx)).wrapping_offset((i) as isize))) as *mut gsi_evt_ctx);
                if ((((*(ctx)).props).intr) == ((0 as u32))) {
                    __kforge_lbl = 13; continue '__kforge_sm;
                }
                if ((((*(ctx)).props).intf) != ((((2 as i32)) as u32))) {
                    {
                        { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d Unexpected irq intf %d\n\0".as_ptr()) as *const u8), ((b"gsi_handle_ieob\0".as_ptr()) as *const u8), (925 as i32), ((*(ctx)).props).intf);
 };
                        if !(gsi_ctx).is_null() {
                            {
                                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d Unexpected irq intf %d\n\0".as_ptr()) as *const u8), ((b"gsi_handle_ieob\0".as_ptr()) as *const u8), (925 as i32), ((*(ctx)).props).intf);
                                }
                            }
                            {
                                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d Unexpected irq intf %d\n\0".as_ptr()) as *const u8), ((b"gsi_handle_ieob\0".as_ptr()) as *const u8), (925 as i32), ((*(ctx)).props).intf);
                                }
                            }
                        }
                    }
                    {
                        __kabi_asm_gsim_gsi_22();
                        {
                            {
                            }
                            core::hint::unreachable_unchecked();
                        }
                    }
                }
                {
                    {
                        (1 as i32);
                        flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut ((*(ctx)).ring).slock)) as *mut spinlock)));
                    }
                    {
                    }
                    {
                    }
                }
                __kforge_lbl = 11;
                continue '__kforge_sm;
            }
            // label: check_again
            11 => {
                cntr = (0 as u64);
                empty = ((1 as i32)) != 0;
                rp = ((((*(ctx)).props).gsi_read_event_ring_rp).unwrap_unchecked())((((&raw mut (*(ctx)).props)) as *mut gsi_evt_ring_props), (*(ctx)).id, ee);
                { let __old = rp; let __nv = (__old | (((((*(ctx)).ring).rp) & ((18446744069414584320 as u64))))); rp = __nv; __nv };
                ((*(ctx)).ring).rp = rp;
                '__kf_loop_2: while ((((*(ctx)).ring).rp_local) != (rp)) {
                    { let __old = cntr; let __nv = (__old).wrapping_add(1); cntr = __nv; __nv };
                    if check_channel_polling(ctx) {
                        cntr = (0 as u64);
                        break '__kf_loop_2;
                    }
                    gsi_process_evt_re(ctx, (((&raw mut (notify))) as *mut gsi_chan_xfer_notify), ((1 as i32)) != 0);
                    empty = ((0 as i32)) != 0;
                }
                if (!(empty)) {
                    gsi_ring_evt_doorbell(ctx);
                }
                if ((cntr) != ((0 as u64))) {
                    __kforge_lbl = 11; continue '__kforge_sm;
                }
                spin_unlock_irqrestore((((&raw mut ((*(ctx)).ring).slock)) as *mut spinlock), flags);
                __kforge_lbl = 12;
                continue '__kforge_sm;
            }
            // label: __kf_if_end_5
            12 => {
                __kforge_lbl = 13;
                continue '__kforge_sm;
            }
            // label: __kf_fstep_4
            13 => {
                { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
                __kforge_lbl = 10; continue '__kforge_sm;
                __kforge_lbl = 14;
                continue '__kforge_sm;
            }
            // label: __kf_fend_4
            14 => {
                __kforge_lbl = 15;
                continue '__kforge_sm;
            }
            // label: __kf_if_end_0
            15 => {
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
}

// source line 956
unsafe extern "C" fn gsi_handle_inter_ee_ch_ctrl(mut ee: i32) {
    let mut ch: u32 = 0 as u32;
    let mut ch_hdl: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    let mut k: i32 = 0 as i32;
    let mut max_k: i32 = 0 as i32;
    if ((((*(gsi_ctx)).per).ver) >= ((((10 as i32)) as u32))) {
        max_k = ((gsihal_get_bit_map_array_size()) as i32);
        {
            k = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = k; let __nv = (__old).wrapping_add(1); k = __nv; __old }; }
                if !(((k) < (max_k))) { break '__kf_loop_1; }
                ch = gsihal_read_reg_nk((((134 as i32)) as u32), ((ee) as u32), ((k) as u32));
                gsihal_write_reg_nk((((134 as i32)) as u32), ((ee) as u32), ((k) as u32), ch);
                {
                    i = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < ((32 as i32)))) { break '__kf_loop_2; }
                        if ((((((((1 as i32)) << ((i) as u32))) as u32)) & (ch))) != 0 {
                            ch_hdl = ((((i).wrapping_add((((32 as i32)).wrapping_mul(k))))) as u32);
                            {
                                { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d ch %u was inter-EE changed\n\0".as_ptr()) as *const u8), ((b"gsi_handle_inter_ee_ch_ctrl\0".as_ptr()) as *const u8), (971 as i32), ch_hdl);
 };
                                if !(gsi_ctx).is_null() {
                                    {
                                        if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                                            ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d ch %u was inter-EE changed\n\0".as_ptr()) as *const u8), ((b"gsi_handle_inter_ee_ch_ctrl\0".as_ptr()) as *const u8), (971 as i32), ch_hdl);
                                        }
                                    }
                                    {
                                        if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                                            ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d ch %u was inter-EE changed\n\0".as_ptr()) as *const u8), ((b"gsi_handle_inter_ee_ch_ctrl\0".as_ptr()) as *const u8), (971 as i32), ch_hdl);
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    } else {
        ch = gsihal_read_reg_n((((21 as i32)) as u32), ((ee) as u32));
        gsihal_write_reg_n((((21 as i32)) as u32), ((ee) as u32), ch);
        {
            i = (0 as i32);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((32 as i32)))) { break '__kf_loop_3; }
                if ((((((((1 as i32)) << ((i) as u32))) as u32)) & (ch))) != 0 {
                    {
                        { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d ch %u was inter-EE changed\n\0".as_ptr()) as *const u8), ((b"gsi_handle_inter_ee_ch_ctrl\0".as_ptr()) as *const u8), (982 as i32), i);
 };
                        if !(gsi_ctx).is_null() {
                            {
                                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d ch %u was inter-EE changed\n\0".as_ptr()) as *const u8), ((b"gsi_handle_inter_ee_ch_ctrl\0".as_ptr()) as *const u8), (982 as i32), i);
                                }
                            }
                            {
                                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d ch %u was inter-EE changed\n\0".as_ptr()) as *const u8), ((b"gsi_handle_inter_ee_ch_ctrl\0".as_ptr()) as *const u8), (982 as i32), i);
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

// source line 988
unsafe extern "C" fn gsi_handle_inter_ee_ev_ctrl(mut ee: i32) {
    let mut ch: u32 = 0 as u32;
    let mut evt_hdl: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    let mut k: i32 = 0 as i32;
    let mut max_k: i32 = 0 as i32;
    if ((((*(gsi_ctx)).per).ver) >= ((((10 as i32)) as u32))) {
        max_k = ((gsihal_get_bit_map_array_size()) as i32);
        {
            k = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = k; let __nv = (__old).wrapping_add(1); k = __nv; __old }; }
                if !(((k) < (max_k))) { break '__kf_loop_1; }
                ch = gsihal_read_reg_nk((((136 as i32)) as u32), ((ee) as u32), ((k) as u32));
                gsihal_write_reg_nk((((137 as i32)) as u32), ((ee) as u32), ((k) as u32), ch);
                {
                    i = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < ((32 as i32)))) { break '__kf_loop_2; }
                        if ((((((((1 as i32)) << ((i) as u32))) as u32)) & (ch))) != 0 {
                            evt_hdl = ((((i).wrapping_add((((32 as i32)).wrapping_mul(k))))) as u32);
                            {
                                { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d evt %u was inter-EE changed\n\0".as_ptr()) as *const u8), ((b"gsi_handle_inter_ee_ev_ctrl\0".as_ptr()) as *const u8), (1004 as i32), evt_hdl);
 };
                                if !(gsi_ctx).is_null() {
                                    {
                                        if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                                            ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d evt %u was inter-EE changed\n\0".as_ptr()) as *const u8), ((b"gsi_handle_inter_ee_ev_ctrl\0".as_ptr()) as *const u8), (1004 as i32), evt_hdl);
                                        }
                                    }
                                    {
                                        if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                                            ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d evt %u was inter-EE changed\n\0".as_ptr()) as *const u8), ((b"gsi_handle_inter_ee_ev_ctrl\0".as_ptr()) as *const u8), (1004 as i32), evt_hdl);
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    } else {
        ch = gsihal_read_reg_n((((23 as i32)) as u32), ((ee) as u32));
        gsihal_write_reg_n((((24 as i32)) as u32), ((ee) as u32), ch);
        {
            i = (0 as i32);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((32 as i32)))) { break '__kf_loop_3; }
                if ((((((((1 as i32)) << ((i) as u32))) as u32)) & (ch))) != 0 {
                    {
                        { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d evt %u was inter-EE changed\n\0".as_ptr()) as *const u8), ((b"gsi_handle_inter_ee_ev_ctrl\0".as_ptr()) as *const u8), (1015 as i32), i);
 };
                        if !(gsi_ctx).is_null() {
                            {
                                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d evt %u was inter-EE changed\n\0".as_ptr()) as *const u8), ((b"gsi_handle_inter_ee_ev_ctrl\0".as_ptr()) as *const u8), (1015 as i32), i);
                                }
                            }
                            {
                                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d evt %u was inter-EE changed\n\0".as_ptr()) as *const u8), ((b"gsi_handle_inter_ee_ev_ctrl\0".as_ptr()) as *const u8), (1015 as i32), i);
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

// source line 1021
unsafe extern "C" fn gsi_handle_general(mut ee: i32) {
    let mut val: u32 = 0 as u32;
    let mut notify: gsi_per_notify = core::mem::zeroed::<gsi_per_notify>();
    let mut gsi_irq_stts: gsihal_reg_cntxt_gsi_irq_stts = core::mem::zeroed::<gsihal_reg_cntxt_gsi_irq_stts>();
    val = gsihal_read_reg_n_fields((((25 as i32)) as u32), ((ee) as u32), (((((&raw mut (gsi_irq_stts))) as *mut gsihal_reg_cntxt_gsi_irq_stts)) as *mut core::ffi::c_void));
    (notify).user_data = ((*(gsi_ctx)).per).user_data;
    if ((gsi_irq_stts).gsi_mcs_stack_ovrflow) != 0 {
        (notify).evt_id = (((7 as i32)) as u32);
    }
    if ((gsi_irq_stts).gsi_cmd_fifo_ovrflow) != 0 {
        (notify).evt_id = (((6 as i32)) as u32);
    }
    if ((gsi_irq_stts).gsi_bus_error) != 0 {
        (notify).evt_id = (((5 as i32)) as u32);
    }
    if ((gsi_irq_stts).gsi_break_point) != 0 {
        (notify).evt_id = (((4 as i32)) as u32);
    }
    if (((*(gsi_ctx)).per).notify_cb).is_some() {
        ((((*(gsi_ctx)).per).notify_cb).unwrap_unchecked())((((&raw mut (notify))) as *mut gsi_per_notify));
    }
    gsihal_write_reg_n((((26 as i32)) as u32), ((ee) as u32), val);
}

// source line 1050
unsafe extern "C" fn gsi_handle_irq() {
    let mut r#type: u32 = 0 as u32;
    let mut ee: i32 = ((((*(gsi_ctx)).per).ee) as i32);
    let mut index: i32 = 0 as i32;
    let mut ctx_type_irq: gsihal_reg_ctx_type_irq = core::mem::zeroed::<gsihal_reg_ctx_type_irq>();
    '__kf_loop_1: while ((1 as i32)) != 0 {
        if (!((((((*(gsi_ctx)).per).clk_status_cb).unwrap_unchecked())()) != 0)) {
            break '__kf_loop_1;
        }
        r#type = gsihal_read_reg_n_fields((((6 as i32)) as u32), ((ee) as u32), (((((&raw mut (ctx_type_irq))) as *mut gsihal_reg_ctx_type_irq)) as *mut core::ffi::c_void));
        if (!((r#type) != 0)) {
            break '__kf_loop_1;
        }
        {
            {  };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d type 0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_handle_irq\0".as_ptr()) as *const u8), (1066 as i32), r#type);
                    }
                }
            }
        }
        index = (*(gsi_ctx)).gsi_isr_cache_index;
        ((*((((&raw mut (*(gsi_ctx)).gsi_isr_cache)) as *mut gsi_log_ts)).wrapping_offset((index) as isize))).timestamp = sched_clock();
        ((*((((&raw mut (*(gsi_ctx)).gsi_isr_cache)) as *mut gsi_log_ts)).wrapping_offset((index) as isize))).qtimer = __arch_counter_get_cntvct();
        ((*((((&raw mut (*(gsi_ctx)).gsi_isr_cache)) as *mut gsi_log_ts)).wrapping_offset((index) as isize))).interrupt_type = r#type;
        { let __lp = ((&raw mut (*(gsi_ctx)).gsi_isr_cache_index)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        if (((*(gsi_ctx)).gsi_isr_cache_index) == ((20 as i32))) {
            (*(gsi_ctx)).gsi_isr_cache_index = (0 as i32);
        }
        if ((ctx_type_irq).ch_ctrl) != 0 {
            gsi_handle_ch_ctrl(ee);
            break '__kf_loop_1;
        }
        if ((ctx_type_irq).ev_ctrl) != 0 {
            gsi_handle_ev_ctrl(ee);
            break '__kf_loop_1;
        }
        if ((ctx_type_irq).glob_ee) != 0 {
            gsi_handle_glob_ee(ee);
        }
        if ((ctx_type_irq).ieob) != 0 {
            gsi_handle_ieob(ee);
        }
        if ((ctx_type_irq).inter_ee_ch_ctrl) != 0 {
            gsi_handle_inter_ee_ch_ctrl(ee);
        }
        if ((ctx_type_irq).inter_ee_ev_ctrl) != 0 {
            gsi_handle_inter_ee_ev_ctrl(ee);
        }
        if ((ctx_type_irq).general) != 0 {
            gsi_handle_general(ee);
        }
    }
}

// source line 1105
unsafe extern "C" fn gsi_isr(mut irq: i32, mut ctxt: *mut core::ffi::c_void) -> u32 {
    if (((*(gsi_ctx)).per).req_clk_cb).is_some() {
        let mut granted: bool = ((0 as i32)) != 0;
        ((((*(gsi_ctx)).per).req_clk_cb).unwrap_unchecked())(((*(gsi_ctx)).per).user_data, (((&raw mut (granted))) as *mut bool));
        if granted {
            gsi_handle_irq();
            ((((*(gsi_ctx)).per).rel_clk_cb).unwrap_unchecked())(((*(gsi_ctx)).per).user_data);
        }
    } else {
        if (!((((((*(gsi_ctx)).per).clk_status_cb).unwrap_unchecked())()) != 0)) {
            if ((atomic_read((((((&raw mut (*(gsi_ctx)).num_unclock_irq)) as *mut atomic_t)) as *const atomic_t))) == ((5 as i32))) {
                ((((*(gsi_ctx)).per).enable_clk_bug_on).unwrap_unchecked())();
            }
            atomic_inc((((&raw mut (*(gsi_ctx)).num_unclock_irq)) as *mut atomic_t));
            return (((1 as i32)) as u32);
        } else {
            atomic_set((((&raw mut (*(gsi_ctx)).num_unclock_irq)) as *mut atomic_t), (0 as i32));
            gsi_handle_irq();
        }
    }
    return (((1 as i32)) as u32);
}

// source line 1129
unsafe extern "C" fn gsi_msi_isr(mut irq: i32, mut ctxt: *mut core::ffi::c_void) -> u32 {
    let mut ee: i32 = 0 as i32;
    let mut rp: u64 = 0 as u64;
    let mut notify: gsi_chan_xfer_notify = core::mem::zeroed::<gsi_chan_xfer_notify>();
    let mut flags: u64 = 0 as u64;
    let mut cntr: u64 = 0 as u64;
    let mut empty: bool = false;
    let mut evt: u8 = 0 as u8;
    let mut msi: u64 = 0 as u64;
    let mut evt_ctxt: *mut gsi_evt_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gsi_evt_ctx);
    let mut qtimer: u64 = 0 as u64;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                ee = ((((*(gsi_ctx)).per).ee) as i32);
                {
                    msi = (0 as u64);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = msi; let __nv = (__old).wrapping_add(1); msi = __nv; __old }; }
                        if !(((msi) < (((((*(gsi_ctx)).msi).num) as u64)))) { break '__kf_loop_1; }
                        if (((*((((&raw mut ((*(gsi_ctx)).msi).irq)) as *mut u32)).wrapping_offset((msi) as isize))) == (((irq) as u32))) {
                            break '__kf_loop_1;
                        }
                    }
                }
                evt = (((*((((&raw mut ((*(gsi_ctx)).msi).evt)) as *mut u32)).wrapping_offset((msi) as isize))) as u8);
                evt_ctxt = (((((((&raw mut (*(gsi_ctx)).evtr)) as *mut gsi_evt_ctx)).wrapping_offset((evt) as isize))) as *mut gsi_evt_ctx);
                if trace_gsi_qtimer_enabled() {
                    qtimer = (0 as u64);
                    qtimer = arch_timer_read_cntpct_el0();
                    trace_gsi_qtimer(qtimer, ((1 as i32)) != 0, evt, (0 as u32), (0 as u32));
                }
                if ((((*(evt_ctxt)).props).intf) != ((((2 as i32)) as u32))) {
                    {
                        { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d Unexpected irq intf %d\n\0".as_ptr()) as *const u8), ((b"gsi_msi_isr\0".as_ptr()) as *const u8), (1160 as i32), ((*(evt_ctxt)).props).intf);
 };
                        if !(gsi_ctx).is_null() {
                            {
                                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d Unexpected irq intf %d\n\0".as_ptr()) as *const u8), ((b"gsi_msi_isr\0".as_ptr()) as *const u8), (1160 as i32), ((*(evt_ctxt)).props).intf);
                                }
                            }
                            {
                                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d Unexpected irq intf %d\n\0".as_ptr()) as *const u8), ((b"gsi_msi_isr\0".as_ptr()) as *const u8), (1160 as i32), ((*(evt_ctxt)).props).intf);
                                }
                            }
                        }
                    }
                    {
                        __kabi_asm_gsim_gsi_23();
                        {
                            {
                            }
                            core::hint::unreachable_unchecked();
                        }
                    }
                }
                gsihal_write_reg_nk((((133 as i32)) as u32), ((ee) as u32), gsihal_get_ch_reg_idx((((*(evt_ctxt)).id) as u32)), gsihal_get_ch_reg_mask((((*(evt_ctxt)).id) as u32)));
                {
                    {
                        (1 as i32);
                        flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut ((*(evt_ctxt)).ring).slock)) as *mut spinlock)));
                    }
                    {
                    }
                    {
                    }
                }
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: check_again
            1 => {
                cntr = (0 as u64);
                empty = ((1 as i32)) != 0;
                rp = ((((*(evt_ctxt)).props).gsi_read_event_ring_rp).unwrap_unchecked())((((&raw mut (*(evt_ctxt)).props)) as *mut gsi_evt_ring_props), (*(evt_ctxt)).id, ee);
                { let __old = rp; let __nv = (__old | (((((*(evt_ctxt)).ring).rp) & ((18446744069414584320 as u64))))); rp = __nv; __nv };
                ((*(evt_ctxt)).ring).rp = rp;
                '__kf_loop_2: while ((((*(evt_ctxt)).ring).rp_local) != (rp)) {
                    { let __old = cntr; let __nv = (__old).wrapping_add(1); cntr = __nv; __nv };
                    if (((((((*(evt_ctxt)).props).exclusive) as i32)) != 0) && ((atomic_read((((((&raw mut (*((*((((&raw mut (*(evt_ctxt)).chan)) as *mut *mut gsi_chan_ctx)).wrapping_offset(((0 as i32)) as isize)))).poll_mode)) as *mut atomic_t)) as *const atomic_t))) != 0)) {
                        cntr = (0 as u64);
                        break '__kf_loop_2;
                    }
                    gsi_process_evt_re(evt_ctxt, (((&raw mut (notify))) as *mut gsi_chan_xfer_notify), ((1 as i32)) != 0);
                    empty = ((0 as i32)) != 0;
                }
                if (!(empty)) {
                    gsi_ring_evt_doorbell(evt_ctxt);
                }
                if ((cntr) != ((0 as u64))) {
                    __kforge_lbl = 1; continue '__kforge_sm;
                }
                spin_unlock_irqrestore((((&raw mut ((*(evt_ctxt)).ring).slock)) as *mut spinlock), flags);
                return (((1 as i32)) as u32);
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as u32
}

// source line 1195
unsafe extern "C" fn gsi_get_max_channels(mut ver: u32) -> u32 {
    let mut max_ch: u32 = (0 as u32);
    let mut hw_param: gsihal_reg_hw_param = core::mem::zeroed::<gsihal_reg_hw_param>();
    let mut hw_param2: gsihal_reg_hw_param2 = core::mem::zeroed::<gsihal_reg_hw_param2>();
    match ((ver) as i128) {
        0 | 14 => '__kf_sw_1: {
            {
                { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d GSI version is not supported %d\n\0".as_ptr()) as *const u8), ((b"gsi_get_max_channels\0".as_ptr()) as *const u8), (1204 as i32), ver);
 };
                if !(gsi_ctx).is_null() {
                    {
                        if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d GSI version is not supported %d\n\0".as_ptr()) as *const u8), ((b"gsi_get_max_channels\0".as_ptr()) as *const u8), (1204 as i32), ver);
                        }
                    }
                    {
                        if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d GSI version is not supported %d\n\0".as_ptr()) as *const u8), ((b"gsi_get_max_channels\0".as_ptr()) as *const u8), (1204 as i32), ver);
                        }
                    }
                }
            }
            { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_gsim_gsi_24();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            gsihal_read_reg_n_fields((((27 as i32)) as u32), ((*(gsi_ctx)).per).ee, (((((&raw mut (hw_param))) as *mut gsihal_reg_hw_param)) as *mut core::ffi::c_void));
            max_ch = (hw_param).gsi_ch_num;
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            gsihal_read_reg_n_fields((((28 as i32)) as u32), ((*(gsi_ctx)).per).ee, (((((&raw mut (hw_param))) as *mut gsihal_reg_hw_param)) as *mut core::ffi::c_void));
            max_ch = (hw_param).gsi_ch_num;
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            gsihal_read_reg_n_fields((((29 as i32)) as u32), ((*(gsi_ctx)).per).ee, (((((&raw mut (hw_param2))) as *mut gsihal_reg_hw_param2)) as *mut core::ffi::c_void));
            max_ch = (hw_param2).gsi_num_ch_per_ee;
            break '__kf_sw_1;
        },
    }
    {
        {  };
        if !(gsi_ctx).is_null() {
            {
                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d max channels %d\n\0".as_ptr()) as *const u8), ((b"gsi_get_max_channels\0".as_ptr()) as *const u8), (1224 as i32), max_ch);
                }
            }
            {
                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d max channels %d\n\0".as_ptr()) as *const u8), ((b"gsi_get_max_channels\0".as_ptr()) as *const u8), (1224 as i32), max_ch);
                }
            }
        }
    }
    return max_ch;
}

// source line 1229
unsafe extern "C" fn gsi_get_max_event_rings(mut ver: u32) -> u32 {
    let mut max_ev: u32 = (0 as u32);
    let mut hw_param: gsihal_reg_hw_param = core::mem::zeroed::<gsihal_reg_hw_param>();
    let mut hw_param2: gsihal_reg_hw_param2 = core::mem::zeroed::<gsihal_reg_hw_param2>();
    let mut hw_param4: gsihal_reg_hw_param4 = core::mem::zeroed::<gsihal_reg_hw_param4>();
    match ((ver) as i128) {
        0 | 14 => '__kf_sw_1: {
            {
                { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d GSI version is not supported %d\n\0".as_ptr()) as *const u8), ((b"gsi_get_max_event_rings\0".as_ptr()) as *const u8), (1239 as i32), ver);
 };
                if !(gsi_ctx).is_null() {
                    {
                        if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d GSI version is not supported %d\n\0".as_ptr()) as *const u8), ((b"gsi_get_max_event_rings\0".as_ptr()) as *const u8), (1239 as i32), ver);
                        }
                    }
                    {
                        if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d GSI version is not supported %d\n\0".as_ptr()) as *const u8), ((b"gsi_get_max_event_rings\0".as_ptr()) as *const u8), (1239 as i32), ver);
                        }
                    }
                }
            }
            { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_gsim_gsi_25();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            gsihal_read_reg_n_fields((((27 as i32)) as u32), ((*(gsi_ctx)).per).ee, (((((&raw mut (hw_param))) as *mut gsihal_reg_hw_param)) as *mut core::ffi::c_void));
            max_ev = (hw_param).gsi_ev_ch_num;
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            gsihal_read_reg_n_fields((((28 as i32)) as u32), ((*(gsi_ctx)).per).ee, (((((&raw mut (hw_param))) as *mut gsihal_reg_hw_param)) as *mut core::ffi::c_void));
            max_ev = (hw_param).gsi_ev_ch_num;
            break '__kf_sw_1;
        },
        10 | 11 | 12 => '__kf_sw_1: {
            gsihal_read_reg_n_fields((((30 as i32)) as u32), ((*(gsi_ctx)).per).ee, (((((&raw mut (hw_param4))) as *mut gsihal_reg_hw_param4)) as *mut core::ffi::c_void));
            max_ev = (hw_param4).gsi_num_ev_per_ee;
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            gsihal_read_reg_n_fields((((29 as i32)) as u32), ((*(gsi_ctx)).per).ee, (((((&raw mut (hw_param2))) as *mut gsihal_reg_hw_param2)) as *mut core::ffi::c_void));
            max_ev = (hw_param2).gsi_num_ev_per_ee;
            break '__kf_sw_1;
        },
    }
    {
        {  };
        if !(gsi_ctx).is_null() {
            {
                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d max event rings %d\n\0".as_ptr()) as *const u8), ((b"gsi_get_max_event_rings\0".as_ptr()) as *const u8), (1266 as i32), max_ev);
                }
            }
            {
                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d max event rings %d\n\0".as_ptr()) as *const u8), ((b"gsi_get_max_event_rings\0".as_ptr()) as *const u8), (1266 as i32), max_ev);
                }
            }
        }
    }
    return max_ev;
}

// source line 1270
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsi_complete_clk_grant(mut dev_hdl: u64) -> i32 {
    let mut flags: u64 = 0 as u64;
    if (!(!(gsi_ctx).is_null())) {
        { {
}
_printk(((b"\x013%s:%d gsi context not allocated\n\0".as_ptr()) as *const u8), ((b"gsi_complete_clk_grant\0".as_ptr()) as *const u8), (1275 as i32)) };
        return ((8 as i32)).wrapping_neg();
    }
    if (!((*(gsi_ctx)).per_registered)) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d no client registered\n\0".as_ptr()) as *const u8), ((b"gsi_complete_clk_grant\0".as_ptr()) as *const u8), (1280 as i32));
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d no client registered\n\0".as_ptr()) as *const u8), ((b"gsi_complete_clk_grant\0".as_ptr()) as *const u8), (1280 as i32));
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d no client registered\n\0".as_ptr()) as *const u8), ((b"gsi_complete_clk_grant\0".as_ptr()) as *const u8), (1280 as i32));
                    }
                }
            }
        }
        return ((6 as i32)).wrapping_neg();
    }
    if ((dev_hdl) != (((gsi_ctx) as u64))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d bad params dev_hdl=0x%lx gsi_ctx=0x%pK\n\0".as_ptr()) as *const u8), ((b"gsi_complete_clk_grant\0".as_ptr()) as *const u8), (1286 as i32), dev_hdl, gsi_ctx);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d bad params dev_hdl=0x%lx gsi_ctx=0x%pK\n\0".as_ptr()) as *const u8), ((b"gsi_complete_clk_grant\0".as_ptr()) as *const u8), (1286 as i32), dev_hdl, gsi_ctx);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d bad params dev_hdl=0x%lx gsi_ctx=0x%pK\n\0".as_ptr()) as *const u8), ((b"gsi_complete_clk_grant\0".as_ptr()) as *const u8), (1286 as i32), dev_hdl, gsi_ctx);
                    }
                }
            }
        }
        return ((6 as i32)).wrapping_neg();
    }
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(gsi_ctx)).slock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    gsi_handle_irq();
    ((((*(gsi_ctx)).per).rel_clk_cb).unwrap_unchecked())(((*(gsi_ctx)).per).user_data);
    spin_unlock_irqrestore((((&raw mut (*(gsi_ctx)).slock)) as *mut spinlock), flags);
    return (0 as i32);
}

// source line 1299
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsi_map_base(mut gsi_base_addr: u64, mut gsi_size: u32, mut ver: u32) -> i32 {
    if (!(!(gsi_ctx).is_null())) {
        { {
}
_printk(((b"\x013%s:%d gsi context not allocated\n\0".as_ptr()) as *const u8), ((b"gsi_map_base\0".as_ptr()) as *const u8), (1302 as i32)) };
        return ((8 as i32)).wrapping_neg();
    }
    (*(gsi_ctx)).base = devm_ioremap((*(gsi_ctx)).dev, gsi_base_addr, ((gsi_size) as u64));
    if (!(!((*(gsi_ctx)).base).is_null())) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d failed to map access to GSI HW\n\0".as_ptr()) as *const u8), ((b"gsi_map_base\0".as_ptr()) as *const u8), (1310 as i32));
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d failed to map access to GSI HW\n\0".as_ptr()) as *const u8), ((b"gsi_map_base\0".as_ptr()) as *const u8), (1310 as i32));
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d failed to map access to GSI HW\n\0".as_ptr()) as *const u8), ((b"gsi_map_base\0".as_ptr()) as *const u8), (1310 as i32));
                    }
                }
            }
        }
        return ((4 as i32)).wrapping_neg();
    }
    {
        {  };
        if !(gsi_ctx).is_null() {
            {
                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d GSI base(%pa) mapped to (%pK) with len (0x%x)\n\0".as_ptr()) as *const u8), ((b"gsi_map_base\0".as_ptr()) as *const u8), (1317 as i32), (((&raw mut (gsi_base_addr))) as *mut u64), (*(gsi_ctx)).base, gsi_size);
                }
            }
            {
                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d GSI base(%pa) mapped to (%pK) with len (0x%x)\n\0".as_ptr()) as *const u8), ((b"gsi_map_base\0".as_ptr()) as *const u8), (1317 as i32), (((&raw mut (gsi_base_addr))) as *mut u64), (*(gsi_ctx)).base, gsi_size);
                }
            }
        }
    }
    gsihal_init(ver, (*(gsi_ctx)).base);
    return (0 as i32);
}

// source line 1326
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsi_unmap_base() -> i32 {
    if (!(!(gsi_ctx).is_null())) {
        { {
}
_printk(((b"\x013%s:%d gsi context not allocated\n\0".as_ptr()) as *const u8), ((b"gsi_unmap_base\0".as_ptr()) as *const u8), (1329 as i32)) };
        return ((8 as i32)).wrapping_neg();
    }
    if (!(!((*(gsi_ctx)).base).is_null())) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d access to GSI HW has not been mapped\n\0".as_ptr()) as *const u8), ((b"gsi_unmap_base\0".as_ptr()) as *const u8), (1334 as i32));
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d access to GSI HW has not been mapped\n\0".as_ptr()) as *const u8), ((b"gsi_unmap_base\0".as_ptr()) as *const u8), (1334 as i32));
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d access to GSI HW has not been mapped\n\0".as_ptr()) as *const u8), ((b"gsi_unmap_base\0".as_ptr()) as *const u8), (1334 as i32));
                    }
                }
            }
        }
        return ((6 as i32)).wrapping_neg();
    }
    devm_iounmap((*(gsi_ctx)).dev, (*(gsi_ctx)).base);
    (*(gsi_ctx)).base = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    return (0 as i32);
}

// source line 1346
unsafe extern "C" fn __gsi_msi_write_msg(mut desc: *mut msi_desc, mut msg: *mut msi_msg) {
    let mut msi: u16 = (0 as u16);
    if (((((((IS_ERR_OR_NULL(((desc) as *const core::ffi::c_void))) as i32)) != 0) || ((((IS_ERR_OR_NULL(((msg) as *const core::ffi::c_void))) as i32)) != 0))) || ((((IS_ERR_OR_NULL(((gsi_ctx) as *const core::ffi::c_void))) as i32)) != 0)) {
        __kabi_asm_gsim_gsi_26();
        {
            {
            }
            core::hint::unreachable_unchecked();
        }
    }
    msi = (*(desc)).msi_index;
    if ((((((msi) as u32)) >= (((*(gsi_ctx)).msi).num))) || ((((generic_test_bit(((msi) as u64), (((((&raw mut ((*(gsi_ctx)).msi).allocated)) as *mut u64)) as *const u64))) as i32)) != 0)) {
        __kabi_asm_gsim_gsi_27();
        {
            {
            }
            core::hint::unreachable_unchecked();
        }
    }
    memcpy((((((((((&raw mut ((*(gsi_ctx)).msi).msg)) as *mut msi_msg)).wrapping_offset((msi) as isize))) as *mut msi_msg)) as *mut core::ffi::c_void), ((msg) as *const core::ffi::c_void), (12u64));
    { {
}
_dev_notice((((*(gsi_ctx)).dev) as *const device), ((b"saved msi %u msg data %u addr 0x%08x%08x\n\0".as_ptr()) as *const u8), ((msi) as i32), (*(msg)).data, (*(msg)).address_hi, (*(msg)).address_lo);
 };
    if (!((*(gsi_ctx)).msi_addr_set)) {
        (*(gsi_ctx)).msi_addr = ((((*((((&raw mut ((*(gsi_ctx)).msi).msg)) as *mut msi_msg)).wrapping_offset((msi) as isize))).address_hi) as u64);
        (*(gsi_ctx)).msi_addr = (((((*(gsi_ctx)).msi_addr) << (((32 as i32)) as u32))) | (((((*((((&raw mut ((*(gsi_ctx)).msi).msg)) as *mut msi_msg)).wrapping_offset((msi) as isize))).address_lo) as u64)));
        (*(gsi_ctx)).msi_addr_set = ((1 as i32)) != 0;
    }
    {
        {  };
        if !(gsi_ctx).is_null() {
            {
                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d saved msi %u msg data %u addr 0x%08x%08x, MSI:0x%llx\n\0".as_ptr()) as *const u8), ((b"__gsi_msi_write_msg\0".as_ptr()) as *const u8), (1379 as i32), ((msi) as i32), (*(msg)).data, (*(msg)).address_hi, (*(msg)).address_lo, (*(gsi_ctx)).msi_addr);
                }
            }
            {
                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d saved msi %u msg data %u addr 0x%08x%08x, MSI:0x%llx\n\0".as_ptr()) as *const u8), ((b"__gsi_msi_write_msg\0".as_ptr()) as *const u8), (1379 as i32), ((msi) as i32), (*(msg)).data, (*(msg)).address_hi, (*(msg)).address_lo, (*(gsi_ctx)).msi_addr);
                }
            }
        }
    }
}

// source line 1382
unsafe extern "C" fn __gsi_request_msi_irq(mut msi: u64) -> i32 {
    let mut result: i32 = (0 as i32);
    if (((generic_test_bit(((((msi) as i32)) as u64), (((((&raw mut ((*(gsi_ctx)).msi).allocated)) as *mut u64)) as *const u64))) as i32)) != 0 {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d MSI %lu already allocated\n\0".as_ptr()) as *const u8), ((b"__gsi_request_msi_irq\0".as_ptr()) as *const u8), (1388 as i32), msi);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d MSI %lu already allocated\n\0".as_ptr()) as *const u8), ((b"__gsi_request_msi_irq\0".as_ptr()) as *const u8), (1388 as i32), msi);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d MSI %lu already allocated\n\0".as_ptr()) as *const u8), ((b"__gsi_request_msi_irq\0".as_ptr()) as *const u8), (1388 as i32), msi);
                    }
                }
            }
        }
        return ((1 as i32)).wrapping_neg();
    }
    result = devm_request_irq((*(gsi_ctx)).dev, (*((((&raw mut ((*(gsi_ctx)).msi).irq)) as *mut u32)).wrapping_offset((msi) as isize)), Some(gsi_msi_isr), (0 as u64), ((b"gsi_msi\0".as_ptr()) as *const u8), ((gsi_ctx) as *mut core::ffi::c_void));
    if (result) != 0 {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d failed to register msi irq %u idx %lu\n\0".as_ptr()) as *const u8), ((b"__gsi_request_msi_irq\0".as_ptr()) as *const u8), (1402 as i32), (*((((&raw mut ((*(gsi_ctx)).msi).irq)) as *mut u32)).wrapping_offset((msi) as isize)), msi);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d failed to register msi irq %u idx %lu\n\0".as_ptr()) as *const u8), ((b"__gsi_request_msi_irq\0".as_ptr()) as *const u8), (1402 as i32), (*((((&raw mut ((*(gsi_ctx)).msi).irq)) as *mut u32)).wrapping_offset((msi) as isize)), msi);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d failed to register msi irq %u idx %lu\n\0".as_ptr()) as *const u8), ((b"__gsi_request_msi_irq\0".as_ptr()) as *const u8), (1402 as i32), (*((((&raw mut ((*(gsi_ctx)).msi).irq)) as *mut u32)).wrapping_offset((msi) as isize)), msi);
                    }
                }
            }
        }
        return ((1 as i32)).wrapping_neg();
    }
    set_bit(((msi) as i64), (((((&raw mut ((*(gsi_ctx)).msi).allocated)) as *mut u64)) as *mut u64));
    return result;
}

// source line 1410
unsafe extern "C" fn __gsi_allocate_msis() -> i32 {
    let mut result: i32 = 0 as i32;
    let mut size: u64 = 0 as u64;
    let mut msi: u64 = 0 as u64;
    '__lbl_err_free_msis: {
        result = (0 as i32);
        size = (0 as u64);
        {
            {  };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d gsi_ctx->dev = %p, gsi_ctx->msi.num = %d\0".as_ptr()) as *const u8), ((b"__gsi_allocate_msis\0".as_ptr()) as *const u8), (1419 as i32), (*(gsi_ctx)).dev, ((*(gsi_ctx)).msi).num);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d gsi_ctx->dev = %p, gsi_ctx->msi.num = %d\0".as_ptr()) as *const u8), ((b"__gsi_allocate_msis\0".as_ptr()) as *const u8), (1419 as i32), (*(gsi_ctx)).dev, ((*(gsi_ctx)).msi).num);
                    }
                }
            }
        }
        result = platform_device_msi_init_and_alloc_irqs((*(gsi_ctx)).dev, ((*(gsi_ctx)).msi).num, Some(__gsi_msi_write_msg));
        if (result) != 0 {
            {
                { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d error allocating platform MSIs - %d\n\0".as_ptr()) as *const u8), ((b"__gsi_allocate_msis\0".as_ptr()) as *const u8), (1428 as i32), result);
 };
                if !(gsi_ctx).is_null() {
                    {
                        if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d error allocating platform MSIs - %d\n\0".as_ptr()) as *const u8), ((b"__gsi_allocate_msis\0".as_ptr()) as *const u8), (1428 as i32), result);
                        }
                    }
                    {
                        if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d error allocating platform MSIs - %d\n\0".as_ptr()) as *const u8), ((b"__gsi_allocate_msis\0".as_ptr()) as *const u8), (1428 as i32), result);
                        }
                    }
                }
            }
            return ((1 as i32)).wrapping_neg();
        }
        {
            {  };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d MSI allocating is succesful\n\0".as_ptr()) as *const u8), ((b"__gsi_allocate_msis\0".as_ptr()) as *const u8), (1431 as i32));
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d MSI allocating is succesful\n\0".as_ptr()) as *const u8), ((b"__gsi_allocate_msis\0".as_ptr()) as *const u8), (1431 as i32));
                    }
                }
            }
        }
        {
            msi = (0 as u64);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = msi; let __nv = (__old).wrapping_add(1); msi = __nv; __old }; }
                if !(((msi) < (((((*(gsi_ctx)).msi).num) as u64)))) { break '__kf_loop_1; }
                (*((((&raw mut ((*(gsi_ctx)).msi).irq)) as *mut u32)).wrapping_offset((msi) as isize)) = msi_get_virq((*(gsi_ctx)).dev, ((msi) as u32));
                if (__gsi_request_msi_irq(msi)) != 0 {
                    {
                        { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d error requesting IRQ for MSI %lu\n\0".as_ptr()) as *const u8), ((b"__gsi_allocate_msis\0".as_ptr()) as *const u8), (1458 as i32), msi);
 };
                        if !(gsi_ctx).is_null() {
                            {
                                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d error requesting IRQ for MSI %lu\n\0".as_ptr()) as *const u8), ((b"__gsi_allocate_msis\0".as_ptr()) as *const u8), (1458 as i32), msi);
                                }
                            }
                            {
                                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d error requesting IRQ for MSI %lu\n\0".as_ptr()) as *const u8), ((b"__gsi_allocate_msis\0".as_ptr()) as *const u8), (1458 as i32), msi);
                                }
                            }
                        }
                    }
                    result = ((1 as i32)).wrapping_neg();
                    break '__lbl_err_free_msis;
                }
                {
                    {  };
                    if !(gsi_ctx).is_null() {
                        {
                            if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                                ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d Requesting IRQ succesful\n\0".as_ptr()) as *const u8), ((b"__gsi_allocate_msis\0".as_ptr()) as *const u8), (1462 as i32));
                            }
                        }
                        {
                            if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                                ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d Requesting IRQ succesful\n\0".as_ptr()) as *const u8), ((b"__gsi_allocate_msis\0".as_ptr()) as *const u8), (1462 as i32));
                            }
                        }
                    }
                }
            }
        }
        return result;
    } // label: err_free_msis
    size = (((8u64)).wrapping_mul({ let __a: u64 = ((((((((*(gsi_ctx)).msi).num) as u64)).wrapping_add((64 as u64)))).wrapping_sub((((1 as i32)) as u64))); let __b: u64 = (64 as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }));
    platform_device_msi_free_irqs_all((*(gsi_ctx)).dev);
    memset((((((&raw mut ((*(gsi_ctx)).msi).allocated)) as *mut u64)) as *mut core::ffi::c_void), (0 as i32), size);
    return result;
    0 as i32
}

// source line 1479
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsi_register_device(mut props: *mut gsi_per_props, mut dev_hdl: *mut u64) -> i32 {
    let mut res: i32 = 0 as i32;
    let mut result: i32 = 0 as i32;
    let mut gsi_status: gsihal_reg_gsi_status = core::mem::zeroed::<gsihal_reg_gsi_status>();
    let mut gen_irq: gsihal_reg_gsi_ee_n_cntxt_gsi_irq = core::mem::zeroed::<gsihal_reg_gsi_ee_n_cntxt_gsi_irq>();
    let mut size: u64 = 0 as u64;
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_err_free_irq: {
        '__lbl_err_free_msis: {
            '__lbl_err_iounmap: {
                result = (0 as i32);
                if (!(!(gsi_ctx).is_null())) {
                    { {
}
_printk(((b"\x013%s:%d gsi context not allocated\n\0".as_ptr()) as *const u8), ((b"gsi_register_device\0".as_ptr()) as *const u8), (1487 as i32)) };
                    return ((8 as i32)).wrapping_neg();
                }
                if (((!(!(props).is_null()))) || ((!(!(dev_hdl).is_null())))) {
                    {
                        { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d bad params props=%pK dev_hdl=%pK\n\0".as_ptr()) as *const u8), ((b"gsi_register_device\0".as_ptr()) as *const u8), (1492 as i32), props, dev_hdl);
 };
                        if !(gsi_ctx).is_null() {
                            {
                                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d bad params props=%pK dev_hdl=%pK\n\0".as_ptr()) as *const u8), ((b"gsi_register_device\0".as_ptr()) as *const u8), (1492 as i32), props, dev_hdl);
                                }
                            }
                            {
                                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d bad params props=%pK dev_hdl=%pK\n\0".as_ptr()) as *const u8), ((b"gsi_register_device\0".as_ptr()) as *const u8), (1492 as i32), props, dev_hdl);
                                }
                            }
                        }
                    }
                    return ((6 as i32)).wrapping_neg();
                }
                if (((((*(props)).ver) <= ((0 as u32)))) || ((((*(props)).ver) >= ((((14 as i32)) as u32))))) {
                    {
                        { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d bad params gsi_ver=%d\n\0".as_ptr()) as *const u8), ((b"gsi_register_device\0".as_ptr()) as *const u8), (1497 as i32), (*(props)).ver);
 };
                        if !(gsi_ctx).is_null() {
                            {
                                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d bad params gsi_ver=%d\n\0".as_ptr()) as *const u8), ((b"gsi_register_device\0".as_ptr()) as *const u8), (1497 as i32), (*(props)).ver);
                                }
                            }
                            {
                                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d bad params gsi_ver=%d\n\0".as_ptr()) as *const u8), ((b"gsi_register_device\0".as_ptr()) as *const u8), (1497 as i32), (*(props)).ver);
                                }
                            }
                        }
                    }
                    return ((6 as i32)).wrapping_neg();
                }
                if (!(((*(props)).notify_cb).is_some())) {
                    {
                        { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d notify callback must be provided\n\0".as_ptr()) as *const u8), ((b"gsi_register_device\0".as_ptr()) as *const u8), (1502 as i32));
 };
                        if !(gsi_ctx).is_null() {
                            {
                                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d notify callback must be provided\n\0".as_ptr()) as *const u8), ((b"gsi_register_device\0".as_ptr()) as *const u8), (1502 as i32));
                                }
                            }
                            {
                                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d notify callback must be provided\n\0".as_ptr()) as *const u8), ((b"gsi_register_device\0".as_ptr()) as *const u8), (1502 as i32));
                                }
                            }
                        }
                    }
                    return ((6 as i32)).wrapping_neg();
                }
                if ((((*(props)).req_clk_cb).is_some()) && ((!(((*(props)).rel_clk_cb).is_some())))) {
                    {
                        { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d rel callback  must be provided\n\0".as_ptr()) as *const u8), ((b"gsi_register_device\0".as_ptr()) as *const u8), (1507 as i32));
 };
                        if !(gsi_ctx).is_null() {
                            {
                                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d rel callback  must be provided\n\0".as_ptr()) as *const u8), ((b"gsi_register_device\0".as_ptr()) as *const u8), (1507 as i32));
                                }
                            }
                            {
                                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d rel callback  must be provided\n\0".as_ptr()) as *const u8), ((b"gsi_register_device\0".as_ptr()) as *const u8), (1507 as i32));
                                }
                            }
                        }
                    }
                    return ((6 as i32)).wrapping_neg();
                }
                if (*(gsi_ctx)).per_registered {
                    {
                        { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d per already registered\n\0".as_ptr()) as *const u8), ((b"gsi_register_device\0".as_ptr()) as *const u8), (1512 as i32));
 };
                        if !(gsi_ctx).is_null() {
                            {
                                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d per already registered\n\0".as_ptr()) as *const u8), ((b"gsi_register_device\0".as_ptr()) as *const u8), (1512 as i32));
                                }
                            }
                            {
                                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d per already registered\n\0".as_ptr()) as *const u8), ((b"gsi_register_device\0".as_ptr()) as *const u8), (1512 as i32));
                                }
                            }
                        }
                    }
                    return ((7 as i32)).wrapping_neg();
                }
                gsihal_destroy();
                gsi_unmap_base();
                {
                    spinlock_check((((&raw mut (*(gsi_ctx)).slock)) as *mut spinlock));
                    (*((((&raw mut (*(gsi_ctx)).slock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
                }
                (*(gsi_ctx)).per = (*(props));
                if (((*(props)).intr) == ((((1 as i32)) as u32))) {
                    if (!(((*(props)).irq) != 0)) {
                        {
                            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d bad irq specified %u\n\0".as_ptr()) as *const u8), ((b"gsi_register_device\0".as_ptr()) as *const u8), (1523 as i32), (*(props)).irq);
 };
                            if !(gsi_ctx).is_null() {
                                {
                                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d bad irq specified %u\n\0".as_ptr()) as *const u8), ((b"gsi_register_device\0".as_ptr()) as *const u8), (1523 as i32), (*(props)).irq);
                                    }
                                }
                                {
                                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d bad irq specified %u\n\0".as_ptr()) as *const u8), ((b"gsi_register_device\0".as_ptr()) as *const u8), (1523 as i32), (*(props)).irq);
                                    }
                                }
                            }
                        }
                        return ((6 as i32)).wrapping_neg();
                    }
                    if running_emulation {
                        res = devm_request_threaded_irq((*(gsi_ctx)).dev, (*(props)).irq, Some(emulator_hard_irq_isr), Some(emulator_soft_irq_isr), (((128 as i32)) as u64), ((b"emulator_intcntrlr\0".as_ptr()) as *const u8), ((gsi_ctx) as *mut core::ffi::c_void));
                    } else {
                        res = devm_request_irq((*(gsi_ctx)).dev, (*(props)).irq, Some(gsi_isr), (((if ((*(props)).req_clk_cb).is_some() { (1 as i32) } else { (4 as i32) })) as u64), ((b"gsi\0".as_ptr()) as *const u8), ((gsi_ctx) as *mut core::ffi::c_void));
                    }
                    if (res) != 0 {
                        {
                            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d failed to register isr for %u\n\0".as_ptr()) as *const u8), ((b"gsi_register_device\0".as_ptr()) as *const u8), (1571 as i32), (*(props)).irq);
 };
                            if !(gsi_ctx).is_null() {
                                {
                                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d failed to register isr for %u\n\0".as_ptr()) as *const u8), ((b"gsi_register_device\0".as_ptr()) as *const u8), (1571 as i32), (*(props)).irq);
                                    }
                                }
                                {
                                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d failed to register isr for %u\n\0".as_ptr()) as *const u8), ((b"gsi_register_device\0".as_ptr()) as *const u8), (1571 as i32), (*(props)).irq);
                                    }
                                }
                            }
                        }
                        return ((1 as i32)).wrapping_neg();
                    }
                    {
                        {  };
                        if !(gsi_ctx).is_null() {
                            {
                                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d succeeded to register isr for %u\n\0".as_ptr()) as *const u8), ((b"gsi_register_device\0".as_ptr()) as *const u8), (1576 as i32), (*(props)).irq);
                                }
                            }
                            {
                                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d succeeded to register isr for %u\n\0".as_ptr()) as *const u8), ((b"gsi_register_device\0".as_ptr()) as *const u8), (1576 as i32), (*(props)).irq);
                                }
                            }
                        }
                    }
                    res = enable_irq_wake((*(props)).irq);
                    if (res) != 0 {
                        { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d failed to enable wake irq %u\n\0".as_ptr()) as *const u8), ((b"gsi_register_device\0".as_ptr()) as *const u8), (1580 as i32), (*(props)).irq);
 };
                        if !(gsi_ctx).is_null() {
                            {
                                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d failed to enable wake irq %u\n\0".as_ptr()) as *const u8), ((b"gsi_register_device\0".as_ptr()) as *const u8), (1580 as i32), (*(props)).irq);
                                }
                            }
                            {
                                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d failed to enable wake irq %u\n\0".as_ptr()) as *const u8), ((b"gsi_register_device\0".as_ptr()) as *const u8), (1580 as i32), (*(props)).irq);
                                }
                            }
                        }
                    } else {
                        { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d GSI irq is wake enabled %u\n\0".as_ptr()) as *const u8), ((b"gsi_register_device\0".as_ptr()) as *const u8), (1582 as i32), (*(props)).irq);
 };
                        if !(gsi_ctx).is_null() {
                            {
                                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d GSI irq is wake enabled %u\n\0".as_ptr()) as *const u8), ((b"gsi_register_device\0".as_ptr()) as *const u8), (1582 as i32), (*(props)).irq);
                                }
                            }
                            {
                                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d GSI irq is wake enabled %u\n\0".as_ptr()) as *const u8), ((b"gsi_register_device\0".as_ptr()) as *const u8), (1582 as i32), (*(props)).irq);
                                }
                            }
                        }
                    }
                } else {
                    {
                        { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d do not support interrupt type %u\n\0".as_ptr()) as *const u8), ((b"gsi_register_device\0".as_ptr()) as *const u8), (1585 as i32), (*(props)).intr);
 };
                        if !(gsi_ctx).is_null() {
                            {
                                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d do not support interrupt type %u\n\0".as_ptr()) as *const u8), ((b"gsi_register_device\0".as_ptr()) as *const u8), (1585 as i32), (*(props)).intr);
                                }
                            }
                            {
                                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d do not support interrupt type %u\n\0".as_ptr()) as *const u8), ((b"gsi_register_device\0".as_ptr()) as *const u8), (1585 as i32), (*(props)).intr);
                                }
                            }
                        }
                    }
                    return ((7 as i32)).wrapping_neg();
                }
                if (((*(gsi_ctx)).msi).num) != 0 {
                    if (__gsi_allocate_msis()) != 0 {
                        {
                            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d failed to allocate MSIs\n\0".as_ptr()) as *const u8), ((b"gsi_register_device\0".as_ptr()) as *const u8), (1592 as i32));
 };
                            if !(gsi_ctx).is_null() {
                                {
                                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d failed to allocate MSIs\n\0".as_ptr()) as *const u8), ((b"gsi_register_device\0".as_ptr()) as *const u8), (1592 as i32));
                                    }
                                }
                                {
                                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d failed to allocate MSIs\n\0".as_ptr()) as *const u8), ((b"gsi_register_device\0".as_ptr()) as *const u8), (1592 as i32));
                                    }
                                }
                            }
                        }
                        break '__lbl_err_free_irq;
                    }
                }
                if (!(!((*(gsi_ctx)).base).is_null())) {
                    res = gsi_map_base((*(props)).phys_addr, (((*(props)).size) as u32), (*(props)).ver);
                    if (res) != 0 {
                        result = res;
                        break '__lbl_err_free_msis;
                    }
                }
                if running_emulation {
                    {
                        {  };
                        if !(gsi_ctx).is_null() {
                            {
                                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d GSI SW ver register value 0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_register_device\0".as_ptr()) as *const u8), (1611 as i32), gsihal_read_reg_n((((31 as i32)) as u32), (0 as u32)));
                                }
                            }
                            {
                                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d GSI SW ver register value 0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_register_device\0".as_ptr()) as *const u8), (1611 as i32), gsihal_read_reg_n((((31 as i32)) as u32), (0 as u32)));
                                }
                            }
                        }
                    }
                    (*(gsi_ctx)).intcntrlr_mem_size = (((*(props)).emulator_intcntrlr_size) as u32);
                    (*(gsi_ctx)).intcntrlr_base = devm_ioremap((*(gsi_ctx)).dev, (*(props)).emulator_intcntrlr_addr, (*(props)).emulator_intcntrlr_size);
                    if (!(!((*(gsi_ctx)).intcntrlr_base).is_null())) {
                        {
                            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d failed to remap emulator's interrupt controller HW\n\0".as_ptr()) as *const u8), ((b"gsi_register_device\0".as_ptr()) as *const u8), (1625 as i32));
 };
                            if !(gsi_ctx).is_null() {
                                {
                                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d failed to remap emulator's interrupt controller HW\n\0".as_ptr()) as *const u8), ((b"gsi_register_device\0".as_ptr()) as *const u8), (1625 as i32));
                                    }
                                }
                                {
                                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d failed to remap emulator's interrupt controller HW\n\0".as_ptr()) as *const u8), ((b"gsi_register_device\0".as_ptr()) as *const u8), (1625 as i32));
                                    }
                                }
                            }
                        }
                        gsi_unmap_base();
                        devm_free_irq((*(gsi_ctx)).dev, (*(props)).irq, ((gsi_ctx) as *mut core::ffi::c_void));
                        result = ((4 as i32)).wrapping_neg();
                        break '__lbl_err_iounmap;
                    }
                    {
                        {  };
                        if !(gsi_ctx).is_null() {
                            {
                                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d Emulator's interrupt controller base(%pa) mapped to (%pK) with len (0x%lx)\n\0".as_ptr()) as *const u8), ((b"gsi_register_device\0".as_ptr()) as *const u8), (1636 as i32), (((&raw mut (*(props)).emulator_intcntrlr_addr)) as *mut u64), (*(gsi_ctx)).intcntrlr_base, (*(props)).emulator_intcntrlr_size);
                                }
                            }
                            {
                                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d Emulator's interrupt controller base(%pa) mapped to (%pK) with len (0x%lx)\n\0".as_ptr()) as *const u8), ((b"gsi_register_device\0".as_ptr()) as *const u8), (1636 as i32), (((&raw mut (*(props)).emulator_intcntrlr_addr)) as *mut u64), (*(gsi_ctx)).intcntrlr_base, (*(props)).emulator_intcntrlr_size);
                                }
                            }
                        }
                    }
                    (*(gsi_ctx)).intcntrlr_gsi_isr = Some(gsi_isr);
                    (*(gsi_ctx)).intcntrlr_client_isr = (*(props)).emulator_intcntrlr_client_isr;
                }
                (*(gsi_ctx)).per_registered = ((1 as i32)) != 0;
                {
                    __mutex_init((((&raw mut (*(gsi_ctx)).mlock)) as *mut mutex), ((b"&gsi_ctx->mlock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
                }
                atomic_set((((&raw mut (*(gsi_ctx)).num_chan)) as *mut atomic_t), (0 as i32));
                atomic_set((((&raw mut (*(gsi_ctx)).num_evt_ring)) as *mut atomic_t), (0 as i32));
                (*(gsi_ctx)).max_ch = gsi_get_max_channels(((*(gsi_ctx)).per).ver);
                if (((*(gsi_ctx)).max_ch) == ((0 as u32))) {
                    gsi_unmap_base();
                    if running_emulation {
                        devm_iounmap((*(gsi_ctx)).dev, (*(gsi_ctx)).intcntrlr_base);
                    }
                    (*(gsi_ctx)).base = { let __lp = ((&raw mut (*(gsi_ctx)).intcntrlr_base)) as *mut *mut core::ffi::c_void; let __v: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void); *__lp = __v; __v };
                    devm_free_irq((*(gsi_ctx)).dev, (*(props)).irq, ((gsi_ctx) as *mut core::ffi::c_void));
                    {
                        { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d failed to get max channels\n\0".as_ptr()) as *const u8), ((b"gsi_register_device\0".as_ptr()) as *const u8), (1654 as i32));
 };
                        if !(gsi_ctx).is_null() {
                            {
                                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d failed to get max channels\n\0".as_ptr()) as *const u8), ((b"gsi_register_device\0".as_ptr()) as *const u8), (1654 as i32));
                                }
                            }
                            {
                                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d failed to get max channels\n\0".as_ptr()) as *const u8), ((b"gsi_register_device\0".as_ptr()) as *const u8), (1654 as i32));
                                }
                            }
                        }
                    }
                    result = ((1 as i32)).wrapping_neg();
                    break '__lbl_err_iounmap;
                }
                (*(gsi_ctx)).max_ev = gsi_get_max_event_rings(((*(gsi_ctx)).per).ver);
                if (((*(gsi_ctx)).max_ev) == ((0 as u32))) {
                    gsi_unmap_base();
                    if running_emulation {
                        devm_iounmap((*(gsi_ctx)).dev, (*(gsi_ctx)).intcntrlr_base);
                    }
                    (*(gsi_ctx)).base = { let __lp = ((&raw mut (*(gsi_ctx)).intcntrlr_base)) as *mut *mut core::ffi::c_void; let __v: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void); *__lp = __v; __v };
                    devm_free_irq((*(gsi_ctx)).dev, (*(props)).irq, ((gsi_ctx) as *mut core::ffi::c_void));
                    {
                        { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d failed to get max event rings\n\0".as_ptr()) as *const u8), ((b"gsi_register_device\0".as_ptr()) as *const u8), (1665 as i32));
 };
                        if !(gsi_ctx).is_null() {
                            {
                                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d failed to get max event rings\n\0".as_ptr()) as *const u8), ((b"gsi_register_device\0".as_ptr()) as *const u8), (1665 as i32));
                                }
                            }
                            {
                                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d failed to get max event rings\n\0".as_ptr()) as *const u8), ((b"gsi_register_device\0".as_ptr()) as *const u8), (1665 as i32));
                                }
                            }
                        }
                    }
                    result = ((1 as i32)).wrapping_neg();
                    break '__lbl_err_iounmap;
                }
                if (((*(gsi_ctx)).max_ev) > ((((31 as i32)) as u32))) {
                    {
                        { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d max event rings are beyond absolute maximum\n\0".as_ptr()) as *const u8), ((b"gsi_register_device\0".as_ptr()) as *const u8), (1671 as i32));
 };
                        if !(gsi_ctx).is_null() {
                            {
                                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d max event rings are beyond absolute maximum\n\0".as_ptr()) as *const u8), ((b"gsi_register_device\0".as_ptr()) as *const u8), (1671 as i32));
                                }
                            }
                            {
                                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d max event rings are beyond absolute maximum\n\0".as_ptr()) as *const u8), ((b"gsi_register_device\0".as_ptr()) as *const u8), (1671 as i32));
                                }
                            }
                        }
                    }
                    result = ((1 as i32)).wrapping_neg();
                    break '__lbl_err_iounmap;
                }
                if ((((((*(props)).mhi_er_id_limits_valid) as i32)) != 0) && ((((*((((&raw mut (*(props)).mhi_er_id_limits)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) > ((((*(gsi_ctx)).max_ev).wrapping_sub((((1 as i32)) as u32))))))) {
                    gsi_unmap_base();
                    if running_emulation {
                        devm_iounmap((*(gsi_ctx)).dev, (*(gsi_ctx)).intcntrlr_base);
                    }
                    (*(gsi_ctx)).base = { let __lp = ((&raw mut (*(gsi_ctx)).intcntrlr_base)) as *mut *mut core::ffi::c_void; let __v: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void); *__lp = __v; __v };
                    devm_free_irq((*(gsi_ctx)).dev, (*(props)).irq, ((gsi_ctx) as *mut core::ffi::c_void));
                    {
                        { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d MHI event ring start id %u is beyond max %u\n\0".as_ptr()) as *const u8), ((b"gsi_register_device\0".as_ptr()) as *const u8), (1684 as i32), (*((((&raw mut (*(props)).mhi_er_id_limits)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*(gsi_ctx)).max_ev);
 };
                        if !(gsi_ctx).is_null() {
                            {
                                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d MHI event ring start id %u is beyond max %u\n\0".as_ptr()) as *const u8), ((b"gsi_register_device\0".as_ptr()) as *const u8), (1684 as i32), (*((((&raw mut (*(props)).mhi_er_id_limits)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*(gsi_ctx)).max_ev);
                                }
                            }
                            {
                                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d MHI event ring start id %u is beyond max %u\n\0".as_ptr()) as *const u8), ((b"gsi_register_device\0".as_ptr()) as *const u8), (1684 as i32), (*((((&raw mut (*(props)).mhi_er_id_limits)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*(gsi_ctx)).max_ev);
                                }
                            }
                        }
                    }
                    result = ((1 as i32)).wrapping_neg();
                    break '__lbl_err_iounmap;
                }
                (*(gsi_ctx)).evt_bmap = (!((((((((1 as i32)) as u64)) << (((*(gsi_ctx)).max_ev) as u32))).wrapping_sub((((1 as i32)) as u64)))));
                if (*(props)).mhi_er_id_limits_valid {
                    { let __lp = ((&raw mut (*(gsi_ctx)).evt_bmap)) as *mut u64; let __old = *__lp; let __nv = (__old | ((((((((((1 as i32)) << (((((*((((&raw mut (*(props)).mhi_er_id_limits)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))).wrapping_add((((1 as i32)) as u32)))) as u32))).wrapping_sub((1 as i32)))) ^ ((((((1 as i32)) << (((*((((&raw mut (*(props)).mhi_er_id_limits)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as u32))).wrapping_sub((1 as i32)))))) as u64))); *__lp = __nv; __nv };
                }
                __gsi_config_type_irq((((*(props)).ee) as i32), (((!((0 as i32)))) as u32), (((!((0 as i32)))) as u32));
                if ((((*(gsi_ctx)).per).ver) >= ((((10 as i32)) as u32))) {
                    __gsi_config_all_ch_irq((((*(props)).ee) as i32), (((!((0 as i32)))) as u32), (((!((0 as i32)))) as u32));
                    __gsi_config_all_evt_irq((((*(props)).ee) as i32), (((!((0 as i32)))) as u32), (((!((0 as i32)))) as u32));
                    __gsi_config_all_ieob_irq((((*(props)).ee) as i32), (((!((0 as i32)))) as u32), (((!((0 as i32)))) as u32));
                } else {
                    __gsi_config_ch_irq((((*(props)).ee) as i32), (((!((0 as i32)))) as u32), (((!((0 as i32)))) as u32));
                    __gsi_config_evt_irq((((*(props)).ee) as i32), (((!((0 as i32)))) as u32), (((!((0 as i32)))) as u32));
                    __gsi_config_ieob_irq((((*(props)).ee) as i32), (((!((0 as i32)))) as u32), (((!((0 as i32)))) as u32));
                }
                __gsi_config_glob_irq((((*(props)).ee) as i32), (((!((0 as i32)))) as u32), (((!((0 as i32)))) as u32));
                __gsi_config_glob_irq((((*(props)).ee) as i32), gsihal_get_glob_irq_en_gp_int1_mask(), (0 as u32));
                (gen_irq).gsi_mcs_stack_ovrflow = (((1 as i32)) as u8);
                (gen_irq).gsi_cmd_fifo_ovrflow = (((1 as i32)) as u8);
                (gen_irq).gsi_bus_error = (((1 as i32)) as u8);
                (gen_irq).gsi_break_point = (0 as u8);
                gsihal_write_reg_n_fields((((5 as i32)) as u32), ((*(gsi_ctx)).per).ee, (((((&raw mut (gen_irq))) as *mut gsihal_reg_gsi_ee_n_cntxt_gsi_irq)) as *const core::ffi::c_void));
                gsihal_write_reg_n((((32 as i32)) as u32), ((*(gsi_ctx)).per).ee, (*(props)).intr);
                if ((((((*(gsi_ctx)).per).ver) >= ((((4 as i32)) as u32)))) && ((((*(props)).intr) != ((0 as u32))))) {
                    gsihal_write_reg_n((((33 as i32)) as u32), ((*(gsi_ctx)).per).ee, (0 as u32));
                    gsihal_write_reg_n((((34 as i32)) as u32), ((*(gsi_ctx)).per).ee, (0 as u32));
                }
                gsihal_read_reg_n_fields((((35 as i32)) as u32), ((*(gsi_ctx)).per).ee, (((((&raw mut (gsi_status))) as *mut gsihal_reg_gsi_status)) as *mut core::ffi::c_void));
                if ((gsi_status).enabled) != 0 {
                    (*(gsi_ctx)).enabled = ((1 as i32)) != 0;
                } else {
                    { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d Manager EE has not enabled GSI, GSI un-usable\n\0".as_ptr()) as *const u8), ((b"gsi_register_device\0".as_ptr()) as *const u8), (1743 as i32));
 };
                    if !(gsi_ctx).is_null() {
                        {
                            if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                                ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d Manager EE has not enabled GSI, GSI un-usable\n\0".as_ptr()) as *const u8), ((b"gsi_register_device\0".as_ptr()) as *const u8), (1743 as i32));
                            }
                        }
                        {
                            if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                                ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d Manager EE has not enabled GSI, GSI un-usable\n\0".as_ptr()) as *const u8), ((b"gsi_register_device\0".as_ptr()) as *const u8), (1743 as i32));
                            }
                        }
                    }
                }
                if ((((*(gsi_ctx)).per).ver) >= ((((2 as i32)) as u32))) {
                    gsihal_write_reg_n((((14 as i32)) as u32), ((*(gsi_ctx)).per).ee, (0 as u32));
                }
                if running_emulation {
                    res = setup_emulator_cntrlr((*(gsi_ctx)).intcntrlr_base, (*(gsi_ctx)).intcntrlr_mem_size);
                    if ((res) != ((0 as i32))) {
                        {
                            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d setup_emulator_cntrlr() failed\n\0".as_ptr()) as *const u8), ((b"gsi_register_device\0".as_ptr()) as *const u8), (1755 as i32));
 };
                            if !(gsi_ctx).is_null() {
                                {
                                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d setup_emulator_cntrlr() failed\n\0".as_ptr()) as *const u8), ((b"gsi_register_device\0".as_ptr()) as *const u8), (1755 as i32));
                                    }
                                }
                                {
                                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d setup_emulator_cntrlr() failed\n\0".as_ptr()) as *const u8), ((b"gsi_register_device\0".as_ptr()) as *const u8), (1755 as i32));
                                    }
                                }
                            }
                        }
                        result = res;
                        break '__lbl_err_iounmap;
                    }
                }
                (*(dev_hdl)) = ((gsi_ctx) as u64);
                (*(gsi_ctx)).gsi_isr_cache_index = (0 as i32);
                return result;
            } // label: err_iounmap
            gsi_unmap_base();
            if (((((running_emulation) as i32)) != 0) && ((((*(gsi_ctx)).intcntrlr_base) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))))) {
                devm_iounmap((*(gsi_ctx)).dev, (*(gsi_ctx)).intcntrlr_base);
            }
            (*(gsi_ctx)).base = { let __lp = ((&raw mut (*(gsi_ctx)).intcntrlr_base)) as *mut *mut core::ffi::c_void; let __v: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void); *__lp = __v; __v };
        } // label: err_free_msis
        if (((*(gsi_ctx)).msi).num) != 0 {
            size = (((8u64)).wrapping_mul({ let __a: u64 = ((((((((*(gsi_ctx)).msi).num) as u64)).wrapping_add((64 as u64)))).wrapping_sub((((1 as i32)) as u64))); let __b: u64 = (64 as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }));
            platform_device_msi_free_irqs_all((*(gsi_ctx)).dev);
            memset((((((&raw mut ((*(gsi_ctx)).msi).allocated)) as *mut u64)) as *mut core::ffi::c_void), (0 as i32), size);
        }
    } // label: err_free_irq
    devm_free_irq((*(gsi_ctx)).dev, (*(props)).irq, ((gsi_ctx) as *mut core::ffi::c_void));
    return result;
    0 as i32
}

// source line 1790
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsi_write_device_scratch(mut dev_hdl: u64, mut val: *mut gsi_device_scratch) -> i32 {
    let mut max_usb_pkt_size: u32 = (0 as u32);
    if (!(!(gsi_ctx).is_null())) {
        { {
}
_printk(((b"\x013%s:%d gsi context not allocated\n\0".as_ptr()) as *const u8), ((b"gsi_write_device_scratch\0".as_ptr()) as *const u8), (1796 as i32)) };
        return ((8 as i32)).wrapping_neg();
    }
    if (!((*(gsi_ctx)).per_registered)) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d no client registered\n\0".as_ptr()) as *const u8), ((b"gsi_write_device_scratch\0".as_ptr()) as *const u8), (1801 as i32));
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d no client registered\n\0".as_ptr()) as *const u8), ((b"gsi_write_device_scratch\0".as_ptr()) as *const u8), (1801 as i32));
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d no client registered\n\0".as_ptr()) as *const u8), ((b"gsi_write_device_scratch\0".as_ptr()) as *const u8), (1801 as i32));
                    }
                }
            }
        }
        return ((6 as i32)).wrapping_neg();
    }
    if ((dev_hdl) != (((gsi_ctx) as u64))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d bad params dev_hdl=0x%lx gsi_ctx=0x%pK\n\0".as_ptr()) as *const u8), ((b"gsi_write_device_scratch\0".as_ptr()) as *const u8), (1807 as i32), dev_hdl, gsi_ctx);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d bad params dev_hdl=0x%lx gsi_ctx=0x%pK\n\0".as_ptr()) as *const u8), ((b"gsi_write_device_scratch\0".as_ptr()) as *const u8), (1807 as i32), dev_hdl, gsi_ctx);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d bad params dev_hdl=0x%lx gsi_ctx=0x%pK\n\0".as_ptr()) as *const u8), ((b"gsi_write_device_scratch\0".as_ptr()) as *const u8), (1807 as i32), dev_hdl, gsi_ctx);
                    }
                }
            }
        }
        return ((6 as i32)).wrapping_neg();
    }
    if ((((((((((*(val)).max_usb_pkt_size_valid) as i32)) != 0) && ((((((*(val)).max_usb_pkt_size) as i32)) != ((1024 as i32)))))) && ((((((*(val)).max_usb_pkt_size) as i32)) != ((512 as i32)))))) && ((((((*(val)).max_usb_pkt_size) as i32)) != ((64 as i32))))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d bad USB max pkt size dev_hdl=0x%lx sz=%u\n\0".as_ptr()) as *const u8), ((b"gsi_write_device_scratch\0".as_ptr()) as *const u8), (1816 as i32), dev_hdl, (((*(val)).max_usb_pkt_size) as i32));
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d bad USB max pkt size dev_hdl=0x%lx sz=%u\n\0".as_ptr()) as *const u8), ((b"gsi_write_device_scratch\0".as_ptr()) as *const u8), (1816 as i32), dev_hdl, (((*(val)).max_usb_pkt_size) as i32));
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d bad USB max pkt size dev_hdl=0x%lx sz=%u\n\0".as_ptr()) as *const u8), ((b"gsi_write_device_scratch\0".as_ptr()) as *const u8), (1816 as i32), dev_hdl, (((*(val)).max_usb_pkt_size) as i32));
                    }
                }
            }
        }
        return ((6 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(gsi_ctx)).mlock)) as *mut mutex));
    if (*(val)).mhi_base_chan_idx_valid {
        __anon_rec_f9cded972df7::__bf_set_mhi_base_chan_idx(((__anon_rec_8aec22c6d3f6::__fld_ptr_s((((&raw mut ((*(gsi_ctx)).scratch).word0)) as *mut __anon_rec_8aec22c6d3f6))) as *mut __anon_rec_f9cded972df7), (((*(val)).mhi_base_chan_idx) as u32));
    }
    if (*(val)).max_usb_pkt_size_valid {
        max_usb_pkt_size = (((2 as i32)) as u32);
        if (((((*(val)).max_usb_pkt_size) as i32)) > ((64 as i32))) {
            max_usb_pkt_size = (((if (((((*(val)).max_usb_pkt_size) as i32)) == ((1024 as i32))) { (1 as i32) } else { (0 as i32) })) as u32);
        }
        __anon_rec_f9cded972df7::__bf_set_max_usb_pkt_size(((__anon_rec_8aec22c6d3f6::__fld_ptr_s((((&raw mut ((*(gsi_ctx)).scratch).word0)) as *mut __anon_rec_8aec22c6d3f6))) as *mut __anon_rec_f9cded972df7), max_usb_pkt_size);
    }
    gsihal_write_reg_n((((36 as i32)) as u32), ((*(gsi_ctx)).per).ee, __anon_rec_8aec22c6d3f6::__fld_get_val((((&raw mut ((*(gsi_ctx)).scratch).word0)) as *const __anon_rec_8aec22c6d3f6)));
    mutex_unlock((((&raw mut (*(gsi_ctx)).mlock)) as *mut mutex));
    return (0 as i32);
}

// source line 1841
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsi_deregister_device(mut dev_hdl: u64, mut force: bool) -> i32 {
    if (!(!(gsi_ctx).is_null())) {
        { {
}
_printk(((b"\x013%s:%d gsi context not allocated\n\0".as_ptr()) as *const u8), ((b"gsi_deregister_device\0".as_ptr()) as *const u8), (1844 as i32)) };
        return ((8 as i32)).wrapping_neg();
    }
    if (!((*(gsi_ctx)).per_registered)) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d no client registered\n\0".as_ptr()) as *const u8), ((b"gsi_deregister_device\0".as_ptr()) as *const u8), (1849 as i32));
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d no client registered\n\0".as_ptr()) as *const u8), ((b"gsi_deregister_device\0".as_ptr()) as *const u8), (1849 as i32));
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d no client registered\n\0".as_ptr()) as *const u8), ((b"gsi_deregister_device\0".as_ptr()) as *const u8), (1849 as i32));
                    }
                }
            }
        }
        return ((6 as i32)).wrapping_neg();
    }
    if ((dev_hdl) != (((gsi_ctx) as u64))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d bad params dev_hdl=0x%lx gsi_ctx=0x%pK\n\0".as_ptr()) as *const u8), ((b"gsi_deregister_device\0".as_ptr()) as *const u8), (1855 as i32), dev_hdl, gsi_ctx);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d bad params dev_hdl=0x%lx gsi_ctx=0x%pK\n\0".as_ptr()) as *const u8), ((b"gsi_deregister_device\0".as_ptr()) as *const u8), (1855 as i32), dev_hdl, gsi_ctx);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d bad params dev_hdl=0x%lx gsi_ctx=0x%pK\n\0".as_ptr()) as *const u8), ((b"gsi_deregister_device\0".as_ptr()) as *const u8), (1855 as i32), dev_hdl, gsi_ctx);
                    }
                }
            }
        }
        return ((6 as i32)).wrapping_neg();
    }
    if (((!(force))) && ((atomic_read((((((&raw mut (*(gsi_ctx)).num_chan)) as *mut atomic_t)) as *const atomic_t))) != 0)) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d cannot deregister %u channels are still connected\n\0".as_ptr()) as *const u8), ((b"gsi_deregister_device\0".as_ptr()) as *const u8), (1861 as i32), atomic_read((((((&raw mut (*(gsi_ctx)).num_chan)) as *mut atomic_t)) as *const atomic_t)));
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d cannot deregister %u channels are still connected\n\0".as_ptr()) as *const u8), ((b"gsi_deregister_device\0".as_ptr()) as *const u8), (1861 as i32), atomic_read((((((&raw mut (*(gsi_ctx)).num_chan)) as *mut atomic_t)) as *const atomic_t)));
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d cannot deregister %u channels are still connected\n\0".as_ptr()) as *const u8), ((b"gsi_deregister_device\0".as_ptr()) as *const u8), (1861 as i32), atomic_read((((((&raw mut (*(gsi_ctx)).num_chan)) as *mut atomic_t)) as *const atomic_t)));
                    }
                }
            }
        }
        return ((7 as i32)).wrapping_neg();
    }
    if (((!(force))) && ((atomic_read((((((&raw mut (*(gsi_ctx)).num_evt_ring)) as *mut atomic_t)) as *const atomic_t))) != 0)) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d cannot deregister %u events are still connected\n\0".as_ptr()) as *const u8), ((b"gsi_deregister_device\0".as_ptr()) as *const u8), (1867 as i32), atomic_read((((((&raw mut (*(gsi_ctx)).num_evt_ring)) as *mut atomic_t)) as *const atomic_t)));
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d cannot deregister %u events are still connected\n\0".as_ptr()) as *const u8), ((b"gsi_deregister_device\0".as_ptr()) as *const u8), (1867 as i32), atomic_read((((((&raw mut (*(gsi_ctx)).num_evt_ring)) as *mut atomic_t)) as *const atomic_t)));
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d cannot deregister %u events are still connected\n\0".as_ptr()) as *const u8), ((b"gsi_deregister_device\0".as_ptr()) as *const u8), (1867 as i32), atomic_read((((((&raw mut (*(gsi_ctx)).num_evt_ring)) as *mut atomic_t)) as *const atomic_t)));
                    }
                }
            }
        }
        return ((7 as i32)).wrapping_neg();
    }
    __gsi_config_type_irq(((((*(gsi_ctx)).per).ee) as i32), (((!((0 as i32)))) as u32), (0 as u32));
    if ((((*(gsi_ctx)).per).ver) >= ((((10 as i32)) as u32))) {
        __gsi_config_all_ch_irq(((((*(gsi_ctx)).per).ee) as i32), (((!((0 as i32)))) as u32), (0 as u32));
        __gsi_config_all_evt_irq(((((*(gsi_ctx)).per).ee) as i32), (((!((0 as i32)))) as u32), (0 as u32));
        __gsi_config_all_ieob_irq(((((*(gsi_ctx)).per).ee) as i32), (((!((0 as i32)))) as u32), (0 as u32));
    } else {
        __gsi_config_ch_irq(((((*(gsi_ctx)).per).ee) as i32), (((!((0 as i32)))) as u32), (0 as u32));
        __gsi_config_evt_irq(((((*(gsi_ctx)).per).ee) as i32), (((!((0 as i32)))) as u32), (0 as u32));
        __gsi_config_ieob_irq(((((*(gsi_ctx)).per).ee) as i32), (((!((0 as i32)))) as u32), (0 as u32));
    }
    __gsi_config_glob_irq(((((*(gsi_ctx)).per).ee) as i32), (((!((0 as i32)))) as u32), (0 as u32));
    __gsi_config_gen_irq(((((*(gsi_ctx)).per).ee) as i32), (((!((0 as i32)))) as u32), (0 as u32));
    if (((*(gsi_ctx)).msi).num) != 0 {
        platform_device_msi_free_irqs_all((*(gsi_ctx)).dev);
    }
    devm_free_irq((*(gsi_ctx)).dev, ((*(gsi_ctx)).per).irq, ((gsi_ctx) as *mut core::ffi::c_void));
    (*(gsi_ctx)).per_registered = ((0 as i32)) != 0;
    return (0 as i32);
}

// source line 1899
unsafe extern "C" fn gsi_program_evt_ring_ctx(mut props: *mut gsi_evt_ring_props, mut evt_id: u8, mut ee: u32) {
    let mut ev_ch_k_cntxt_0: gsihal_reg_ev_ch_k_cntxt_0 = core::mem::zeroed::<gsihal_reg_ev_ch_k_cntxt_0>();
    let mut ev_ch_k_cntxt_1: gsihal_reg_ev_ch_k_cntxt_1 = core::mem::zeroed::<gsihal_reg_ev_ch_k_cntxt_1>();
    let mut ev_ch_k_cntxt_2: gsihal_reg_ev_ch_k_cntxt_2 = core::mem::zeroed::<gsihal_reg_ev_ch_k_cntxt_2>();
    let mut ev_ch_k_cntxt_3: gsihal_reg_ev_ch_k_cntxt_3 = core::mem::zeroed::<gsihal_reg_ev_ch_k_cntxt_3>();
    let mut ev_ch_k_cntxt_8: gsihal_reg_ev_ch_k_cntxt_8 = core::mem::zeroed::<gsihal_reg_ev_ch_k_cntxt_8>();
    let mut ev_ch_k_cntxt_9: gsihal_reg_ev_ch_k_cntxt_9 = core::mem::zeroed::<gsihal_reg_ev_ch_k_cntxt_9>();
    let mut ev_ch_k_cntxt_10: gsihal_reg_ev_ch_k_cntxt_10 = core::mem::zeroed::<gsihal_reg_ev_ch_k_cntxt_10>();
    let mut ev_ch_k_cntxt_11: gsihal_reg_ev_ch_k_cntxt_11 = core::mem::zeroed::<gsihal_reg_ev_ch_k_cntxt_11>();
    let mut ev_ch_k_cntxt_12: gsihal_reg_ev_ch_k_cntxt_12 = core::mem::zeroed::<gsihal_reg_ev_ch_k_cntxt_12>();
    let mut ev_ch_k_cntxt_13: gsihal_reg_ev_ch_k_cntxt_13 = core::mem::zeroed::<gsihal_reg_ev_ch_k_cntxt_13>();
    {
        {  };
        if !(gsi_ctx).is_null() {
            {
                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d intf=%u intr=%u re=%u\n\0".as_ptr()) as *const u8), ((b"gsi_program_evt_ring_ctx\0".as_ptr()) as *const u8), (1914 as i32), (*(props)).intf, (*(props)).intr, (*(props)).re_size);
                }
            }
            {
                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d intf=%u intr=%u re=%u\n\0".as_ptr()) as *const u8), ((b"gsi_program_evt_ring_ctx\0".as_ptr()) as *const u8), (1914 as i32), (*(props)).intf, (*(props)).intr, (*(props)).re_size);
                }
            }
        }
    }
    (ev_ch_k_cntxt_0).chtype = (*(props)).intf;
    (ev_ch_k_cntxt_0).intype = (*(props)).intr;
    (ev_ch_k_cntxt_0).element_size = (*(props)).re_size;
    gsihal_write_reg_nk_fields((((12 as i32)) as u32), ee, ((evt_id) as u32), (((((&raw mut (ev_ch_k_cntxt_0))) as *mut gsihal_reg_ev_ch_k_cntxt_0)) as *const core::ffi::c_void));
    (ev_ch_k_cntxt_1).r_length = (*(props)).ring_len;
    gsihal_write_reg_nk_fields((((37 as i32)) as u32), ee, ((evt_id) as u32), (((((&raw mut (ev_ch_k_cntxt_1))) as *mut gsihal_reg_ev_ch_k_cntxt_1)) as *const core::ffi::c_void));
    (ev_ch_k_cntxt_2).r_base_addr_lsbs = (((((*(props)).ring_base_addr) & ((4294967295 as u64)))) as u32);
    gsihal_write_reg_nk_fields((((38 as i32)) as u32), ee, ((evt_id) as u32), (((((&raw mut (ev_ch_k_cntxt_2))) as *mut gsihal_reg_ev_ch_k_cntxt_2)) as *const core::ffi::c_void));
    (ev_ch_k_cntxt_3).r_base_addr_msbs = (((((((*(props)).ring_base_addr) & ((18446744069414584320 as u64)))) >> (((32 as i32)) as u32))) as u32);
    gsihal_write_reg_nk_fields((((39 as i32)) as u32), ee, ((evt_id) as u32), (((((&raw mut (ev_ch_k_cntxt_3))) as *mut gsihal_reg_ev_ch_k_cntxt_3)) as *const core::ffi::c_void));
    (ev_ch_k_cntxt_8).int_modt = (((*(props)).int_modt) as u32);
    (ev_ch_k_cntxt_8).int_modc = (((*(props)).int_modc) as u32);
    gsihal_write_reg_nk_fields((((40 as i32)) as u32), ee, ((evt_id) as u32), (((((&raw mut (ev_ch_k_cntxt_8))) as *mut gsihal_reg_ev_ch_k_cntxt_8)) as *const core::ffi::c_void));
    (ev_ch_k_cntxt_9).intvec = (*(props)).intvec;
    gsihal_write_reg_nk_fields((((41 as i32)) as u32), ee, ((evt_id) as u32), (((((&raw mut (ev_ch_k_cntxt_9))) as *mut gsihal_reg_ev_ch_k_cntxt_9)) as *const core::ffi::c_void));
    if (((*(props)).intf) != ((((15 as i32)) as u32))) {
        (ev_ch_k_cntxt_10).msi_addr_lsb = (((((*(props)).msi_addr) & ((4294967295 as u64)))) as u32);
        gsihal_write_reg_nk_fields((((42 as i32)) as u32), ee, ((evt_id) as u32), (((((&raw mut (ev_ch_k_cntxt_10))) as *mut gsihal_reg_ev_ch_k_cntxt_10)) as *const core::ffi::c_void));
        (ev_ch_k_cntxt_11).msi_addr_msb = (((((((*(props)).msi_addr) & ((18446744069414584320 as u64)))) >> (((32 as i32)) as u32))) as u32);
        gsihal_write_reg_nk_fields((((43 as i32)) as u32), ee, ((evt_id) as u32), (((((&raw mut (ev_ch_k_cntxt_11))) as *mut gsihal_reg_ev_ch_k_cntxt_11)) as *const core::ffi::c_void));
        (ev_ch_k_cntxt_12).rp_update_addr_lsb = (((((*(props)).rp_update_addr) & ((4294967295 as u64)))) as u32);
        gsihal_write_reg_nk_fields((((44 as i32)) as u32), ee, ((evt_id) as u32), (((((&raw mut (ev_ch_k_cntxt_12))) as *mut gsihal_reg_ev_ch_k_cntxt_12)) as *const core::ffi::c_void));
        (ev_ch_k_cntxt_13).rp_update_addr_msb = (((((((*(props)).rp_update_addr) & ((18446744069414584320 as u64)))) >> (((32 as i32)) as u32))) as u32);
        gsihal_write_reg_nk_fields((((45 as i32)) as u32), ee, ((evt_id) as u32), (((((&raw mut (ev_ch_k_cntxt_13))) as *mut gsihal_reg_ev_ch_k_cntxt_13)) as *const core::ffi::c_void));
    } else {
        (ev_ch_k_cntxt_10).rp_addr_lsb = (((((*(props)).rp_update_addr) & ((4294967295 as u64)))) as u32);
        gsihal_write_reg_nk_fields((((42 as i32)) as u32), ee, ((evt_id) as u32), (((((&raw mut (ev_ch_k_cntxt_10))) as *mut gsihal_reg_ev_ch_k_cntxt_10)) as *const core::ffi::c_void));
        (ev_ch_k_cntxt_11).rp_addr_msb = (((((((*(props)).rp_update_addr) & ((18446744069414584320 as u64)))) >> (((32 as i32)) as u32))) as u32);
        gsihal_write_reg_nk_fields((((43 as i32)) as u32), ee, ((evt_id) as u32), (((((&raw mut (ev_ch_k_cntxt_11))) as *mut gsihal_reg_ev_ch_k_cntxt_11)) as *const core::ffi::c_void));
    }
}

// source line 1984
unsafe extern "C" fn gsi_init_evt_ring(mut props: *mut gsi_evt_ring_props, mut ctx: *mut gsi_ring_ctx) {
    (*(ctx)).base_va = (((*(props)).ring_base_vaddr) as u64);
    (*(ctx)).base = (*(props)).ring_base_addr;
    (*(ctx)).wp = (*(ctx)).base;
    (*(ctx)).rp = (*(ctx)).base;
    (*(ctx)).wp_local = (*(ctx)).base;
    (*(ctx)).rp_local = (*(ctx)).base;
    (*(ctx)).len = (*(props)).ring_len;
    (*(ctx)).elem_sz = (((*(props)).re_size) as u8);
    (*(ctx)).max_num_elem = (((({ let __a: u32 = (*(ctx)).len; let __b: u32 = (((*(ctx)).elem_sz) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_sub((((1 as i32)) as u32)))) as u16);
    (*(ctx)).end = (((*(ctx)).base).wrapping_add((((((((((*(ctx)).max_num_elem) as i32)).wrapping_add((1 as i32)))).wrapping_mul((((*(ctx)).elem_sz) as i32)))) as u64)));
    if !((*(props)).rp_update_vaddr).is_null() {
        (*((((*(props)).rp_update_vaddr) as *mut u64))) = (*(ctx)).rp_local;
    }
}

// source line 2002
unsafe extern "C" fn gsi_prime_evt_ring(mut ctx: *mut gsi_evt_ctx) {
    let mut flags: u64 = 0 as u64;
    let mut db: gsihal_reg_gsi_ee_n_ev_ch_k_doorbell_1 = core::mem::zeroed::<gsihal_reg_gsi_ee_n_ev_ch_k_doorbell_1>();
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut ((*(ctx)).ring).slock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    memset(((((*(ctx)).ring).base_va) as *mut core::ffi::c_void), (0 as i32), ((((*(ctx)).ring).len) as u64));
    ((*(ctx)).ring).wp_local = ((((*(ctx)).ring).base).wrapping_add(((((((((*(ctx)).ring).max_num_elem) as i32)).wrapping_mul(((((*(ctx)).ring).elem_sz) as i32)))) as u64)));
    (db).write_ptr_msb = ((((((((*(ctx)).ring).wp_local) & ((18446744069414584320 as u64)))) >> (((32 as i32)) as u32))) as u32);
    gsihal_write_reg_nk_fields((((46 as i32)) as u32), ((*(gsi_ctx)).per).ee, (((*(ctx)).id) as u32), (((((&raw mut (db))) as *mut gsihal_reg_gsi_ee_n_ev_ch_k_doorbell_1)) as *const core::ffi::c_void));
    gsi_ring_evt_doorbell(ctx);
    spin_unlock_irqrestore((((&raw mut ((*(ctx)).ring).slock)) as *mut spinlock), flags);
}

// source line 2021
unsafe extern "C" fn gsi_prime_evt_ring_wdi(mut ctx: *mut gsi_evt_ctx) {
    let mut flags: u64 = 0 as u64;
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut ((*(ctx)).ring).slock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    if (((*(ctx)).ring).base_va) != 0 {
        memset(((((*(ctx)).ring).base_va) as *mut core::ffi::c_void), (0 as i32), ((((*(ctx)).ring).len) as u64));
    }
    ((*(ctx)).ring).wp_local = ((((*(ctx)).ring).base).wrapping_add(((((((((((*(ctx)).ring).max_num_elem) as i32)).wrapping_add((2 as i32)))).wrapping_mul(((((*(ctx)).ring).elem_sz) as i32)))) as u64)));
    gsi_ring_evt_doorbell(ctx);
    spin_unlock_irqrestore((((&raw mut ((*(ctx)).ring).slock)) as *mut spinlock), flags);
}

// source line 2034
unsafe extern "C" fn gsi_validate_evt_ring_props(mut props: *mut gsi_evt_ring_props) -> i32 {
    let mut ra: u64 = 0 as u64;
    if (((((((((((*(props)).re_size) == ((((4 as i32)) as u32)))) && (({ let __a: u32 = (*(props)).ring_len; let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) != 0))) || ((((((*(props)).re_size) == ((((8 as i32)) as u32)))) && (({ let __a: u32 = (*(props)).ring_len; let __b: u32 = (((8 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) != 0))))) || ((((((*(props)).re_size) == ((((16 as i32)) as u32)))) && (({ let __a: u32 = (*(props)).ring_len; let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) != 0))))) || ((((((*(props)).re_size) == ((((32 as i32)) as u32)))) && (({ let __a: u32 = (*(props)).ring_len; let __b: u32 = (((32 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) != 0)))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d bad params ring_len %u not a multiple of RE size %u\n\0".as_ptr()) as *const u8), ((b"gsi_validate_evt_ring_props\0".as_ptr()) as *const u8), (2047 as i32), (*(props)).ring_len, (*(props)).re_size);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d bad params ring_len %u not a multiple of RE size %u\n\0".as_ptr()) as *const u8), ((b"gsi_validate_evt_ring_props\0".as_ptr()) as *const u8), (2047 as i32), (*(props)).ring_len, (*(props)).re_size);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d bad params ring_len %u not a multiple of RE size %u\n\0".as_ptr()) as *const u8), ((b"gsi_validate_evt_ring_props\0".as_ptr()) as *const u8), (2047 as i32), (*(props)).ring_len, (*(props)).re_size);
                    }
                }
            }
        }
        return ((6 as i32)).wrapping_neg();
    }
    if (!(gsihal_check_ring_length_valid((*(props)).ring_len, (*(props)).re_size))) {
        return ((6 as i32)).wrapping_neg();
    }
    ra = (*(props)).ring_base_addr;
    { let mut __base: u32 = ((__roundup_pow_of_two((((*(props)).ring_len) as u64))) as u32);
let mut __rem: u32 = (({ let __a: u64 = ra; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
ra = { let __a: u64 = ra; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem };
    if (((*(props)).ring_base_addr) != (((ra).wrapping_mul(__roundup_pow_of_two((((*(props)).ring_len) as u64)))))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d bad params ring base not aligned 0x%llx align 0x%lx\n\0".as_ptr()) as *const u8), ((b"gsi_validate_evt_ring_props\0".as_ptr()) as *const u8), (2060 as i32), (*(props)).ring_base_addr, __roundup_pow_of_two((((*(props)).ring_len) as u64)));
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d bad params ring base not aligned 0x%llx align 0x%lx\n\0".as_ptr()) as *const u8), ((b"gsi_validate_evt_ring_props\0".as_ptr()) as *const u8), (2060 as i32), (*(props)).ring_base_addr, __roundup_pow_of_two((((*(props)).ring_len) as u64)));
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d bad params ring base not aligned 0x%llx align 0x%lx\n\0".as_ptr()) as *const u8), ((b"gsi_validate_evt_ring_props\0".as_ptr()) as *const u8), (2060 as i32), (*(props)).ring_base_addr, __roundup_pow_of_two((((*(props)).ring_len) as u64)));
                    }
                }
            }
        }
        return ((6 as i32)).wrapping_neg();
    }
    if (((((*(props)).intf) == ((((2 as i32)) as u32)))) && ((!(!((*(props)).ring_base_vaddr).is_null())))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d protocol %u requires ring base VA\n\0".as_ptr()) as *const u8), ((b"gsi_validate_evt_ring_props\0".as_ptr()) as *const u8), (2066 as i32), (*(props)).intf);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d protocol %u requires ring base VA\n\0".as_ptr()) as *const u8), ((b"gsi_validate_evt_ring_props\0".as_ptr()) as *const u8), (2066 as i32), (*(props)).intf);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d protocol %u requires ring base VA\n\0".as_ptr()) as *const u8), ((b"gsi_validate_evt_ring_props\0".as_ptr()) as *const u8), (2066 as i32), (*(props)).intf);
                    }
                }
            }
        }
        return ((6 as i32)).wrapping_neg();
    }
    if (((((*(props)).intf) == ((0 as u32)))) && ((((((!((*(props)).evchid_valid))) || ((((((*(props)).evchid) as u32)) > ((*((((&raw mut ((*(gsi_ctx)).per).mhi_er_id_limits)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))))))) || ((((((*(props)).evchid) as u32)) < ((*((((&raw mut ((*(gsi_ctx)).per).mhi_er_id_limits)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)))))))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d MHI requires evchid valid=%d val=%u\n\0".as_ptr()) as *const u8), ((b"gsi_validate_evt_ring_props\0".as_ptr()) as *const u8), (2075 as i32), (((*(props)).evchid_valid) as i32), (((*(props)).evchid) as i32));
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d MHI requires evchid valid=%d val=%u\n\0".as_ptr()) as *const u8), ((b"gsi_validate_evt_ring_props\0".as_ptr()) as *const u8), (2075 as i32), (((*(props)).evchid_valid) as i32), (((*(props)).evchid) as i32));
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d MHI requires evchid valid=%d val=%u\n\0".as_ptr()) as *const u8), ((b"gsi_validate_evt_ring_props\0".as_ptr()) as *const u8), (2075 as i32), (((*(props)).evchid_valid) as i32), (((*(props)).evchid) as i32));
                    }
                }
            }
        }
        return ((6 as i32)).wrapping_neg();
    }
    if (((((*(props)).intf) != ((0 as u32)))) && (((((*(props)).evchid_valid) as i32)) != 0)) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d protocol %u cannot specify evchid\n\0".as_ptr()) as *const u8), ((b"gsi_validate_evt_ring_props\0".as_ptr()) as *const u8), (2081 as i32), (*(props)).intf);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d protocol %u cannot specify evchid\n\0".as_ptr()) as *const u8), ((b"gsi_validate_evt_ring_props\0".as_ptr()) as *const u8), (2081 as i32), (*(props)).intf);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d protocol %u cannot specify evchid\n\0".as_ptr()) as *const u8), ((b"gsi_validate_evt_ring_props\0".as_ptr()) as *const u8), (2081 as i32), (*(props)).intf);
                    }
                }
            }
        }
        return ((6 as i32)).wrapping_neg();
    }
    if (!(((*(props)).err_cb).is_some())) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d err callback must be provided\n\0".as_ptr()) as *const u8), ((b"gsi_validate_evt_ring_props\0".as_ptr()) as *const u8), (2086 as i32));
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d err callback must be provided\n\0".as_ptr()) as *const u8), ((b"gsi_validate_evt_ring_props\0".as_ptr()) as *const u8), (2086 as i32));
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d err callback must be provided\n\0".as_ptr()) as *const u8), ((b"gsi_validate_evt_ring_props\0".as_ptr()) as *const u8), (2086 as i32));
                    }
                }
            }
        }
        return ((6 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 2106
unsafe extern "C" fn gsi_cleanup_xfer_user_data(mut chan_hdl: u64, mut cleanup_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void)>) -> i32 {
    let mut ctx: *mut gsi_chan_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gsi_chan_ctx);
    let mut i: u64 = 0 as u64;
    let mut rp_idx: u16 = 0 as u16;
    ctx = (((((((&raw mut (*(gsi_ctx)).chan)) as *mut gsi_chan_ctx)).wrapping_offset((chan_hdl) as isize))) as *mut gsi_chan_ctx);
    if (((*(ctx)).state) != ((((1 as i32)) as u32))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d bad state %d\n\0".as_ptr()) as *const u8), ((b"gsi_cleanup_xfer_user_data\0".as_ptr()) as *const u8), (2115 as i32), (*(ctx)).state);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d bad state %d\n\0".as_ptr()) as *const u8), ((b"gsi_cleanup_xfer_user_data\0".as_ptr()) as *const u8), (2115 as i32), (*(ctx)).state);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d bad state %d\n\0".as_ptr()) as *const u8), ((b"gsi_cleanup_xfer_user_data\0".as_ptr()) as *const u8), (2115 as i32), (*(ctx)).state);
                    }
                }
            }
        }
        return ((7 as i32)).wrapping_neg();
    }
    if ((((*(ctx)).props).prot) == ((((5 as i32)) as u32))) {
        let mut user_data_size: u64 = ((((((((((*(ctx)).ring).max_num_elem) as i32)).wrapping_add((1 as i32)))).wrapping_add((17 as i32)))) as u64);
        {
            i = (0 as u64);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (user_data_size))) { break '__kf_loop_1; }
                if ((*((*(ctx)).user_data).wrapping_offset((i) as isize))).valid {
                    ((cleanup_cb).unwrap_unchecked())(((*(ctx)).props).chan_user_data, ((*((*(ctx)).user_data).wrapping_offset((i) as isize))).p);
                }
            }
        }
    } else {
        '__kf_loop_2: while ((((*(ctx)).ring).rp_local) != (((*(ctx)).ring).wp_local)) {
            rp_idx = gsi_find_idx_from_addr((((&raw mut (*(ctx)).ring)) as *mut gsi_ring_ctx), ((*(ctx)).ring).rp_local);
            { let mut __ret_warn_on: i32 = (((!((!((!(((*((*(ctx)).user_data).wrapping_offset((rp_idx) as isize))).valid))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_gsim_gsi_28();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
            if ((*((*(ctx)).user_data).wrapping_offset((rp_idx) as isize))).valid {
                ((cleanup_cb).unwrap_unchecked())(((*(ctx)).props).chan_user_data, ((*((*(ctx)).user_data).wrapping_offset((rp_idx) as isize))).p);
            }
            gsi_incr_ring_rp((((&raw mut (*(ctx)).ring)) as *mut gsi_ring_ctx));
        }
    }
    return (0 as i32);
}

// source line 2154
#[inline(always)]
unsafe extern "C" fn gsi_read_event_ring_rp_ddr(mut props: *mut gsi_evt_ring_props, mut id: u8, mut ee: i32) -> u64 {
    return ((readl_relaxed((((*(props)).rp_update_vaddr) as *const core::ffi::c_void))) as u64);
}

// source line 2170
#[inline(always)]
unsafe extern "C" fn gsi_read_event_ring_rp_reg(mut props: *mut gsi_evt_ring_props, mut id: u8, mut ee: i32) -> u64 {
    let mut rp: u64 = ((gsihal_read_reg_nk((((71 as i32)) as u32), ((ee) as u32), ((id) as u32))) as u64);
    { let __old = rp; let __nv = (__old | (((((gsihal_read_reg_nk((((72 as i32)) as u32), ((ee) as u32), ((id) as u32))) as u64)) << (((32 as i32)) as u32)))); rp = __nv; __nv };
    return rp;
}

// source line 2181
unsafe extern "C" fn __gsi_pair_msi(mut ctx: *mut gsi_evt_ctx, mut props: *mut gsi_evt_ring_props) -> i32 {
    let mut result: i32 = (0 as i32);
    let mut msi: u64 = (0 as u64);
    if (((((((IS_ERR_OR_NULL(((ctx) as *const core::ffi::c_void))) as i32)) != 0) || ((((IS_ERR_OR_NULL(((props) as *const core::ffi::c_void))) as i32)) != 0))) || ((((IS_ERR_OR_NULL(((gsi_ctx) as *const core::ffi::c_void))) as i32)) != 0)) {
        __kabi_asm_gsim_gsi_29();
        {
            {
            }
            core::hint::unreachable_unchecked();
        }
    }
    msi = find_first_zero_bit((((((&raw mut ((*(gsi_ctx)).msi).used)) as *mut u64)) as *const u64), ((((*(gsi_ctx)).msi).num) as u64));
    if ((msi) >= (((((*(gsi_ctx)).msi).num) as u64))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d No free MSIs for evt %u\n\0".as_ptr()) as *const u8), ((b"__gsi_pair_msi\0".as_ptr()) as *const u8), (2193 as i32), (((*(ctx)).id) as i32));
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d No free MSIs for evt %u\n\0".as_ptr()) as *const u8), ((b"__gsi_pair_msi\0".as_ptr()) as *const u8), (2193 as i32), (((*(ctx)).id) as i32));
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d No free MSIs for evt %u\n\0".as_ptr()) as *const u8), ((b"__gsi_pair_msi\0".as_ptr()) as *const u8), (2193 as i32), (((*(ctx)).id) as i32));
                    }
                }
            }
        }
        return ((1 as i32)).wrapping_neg();
    }
    if (!((((generic_test_bit(((((msi) as i32)) as u64), (((((&raw mut ((*(gsi_ctx)).msi).allocated)) as *mut u64)) as *const u64))) as i32)) != 0)) {
        {
            {  };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d MSI %lu not allocated\n\0".as_ptr()) as *const u8), ((b"__gsi_pair_msi\0".as_ptr()) as *const u8), (2199 as i32), msi);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d MSI %lu not allocated\n\0".as_ptr()) as *const u8), ((b"__gsi_pair_msi\0".as_ptr()) as *const u8), (2199 as i32), msi);
                    }
                }
            }
        }
        return ((1 as i32)).wrapping_neg();
    }
    (*((((&raw mut ((*(gsi_ctx)).msi).evt)) as *mut u32)).wrapping_offset((msi) as isize)) = (((*(ctx)).id) as u32);
    set_bit((((((*(ctx)).id) as i32)) as i64), (((((&raw mut ((*(gsi_ctx)).msi).mask)) as *mut u64)) as *mut u64));
    (*(props)).intvec = ((*((((&raw mut ((*(gsi_ctx)).msi).msg)) as *mut msi_msg)).wrapping_offset((msi) as isize))).data;
    (*(props)).msi_addr = ((((((((*((((&raw mut ((*(gsi_ctx)).msi).msg)) as *mut msi_msg)).wrapping_offset((msi) as isize))).address_hi) as u64)) << (((32 as i32)) as u32))) | (((((*((((&raw mut ((*(gsi_ctx)).msi).msg)) as *mut msi_msg)).wrapping_offset((msi) as isize))).address_lo) as u64)));
    {
        {  };
        if !(gsi_ctx).is_null() {
            {
                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d props->intvec = %d, props->msi_addr = %llu\n\0".as_ptr()) as *const u8), ((b"__gsi_pair_msi\0".as_ptr()) as *const u8), (2213 as i32), (*(props)).intvec, (*(props)).msi_addr);
                }
            }
            {
                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d props->intvec = %d, props->msi_addr = %llu\n\0".as_ptr()) as *const u8), ((b"__gsi_pair_msi\0".as_ptr()) as *const u8), (2213 as i32), (*(props)).intvec, (*(props)).msi_addr);
                }
            }
        }
    }
    if (((*(props)).msi_addr) == ((0 as u64))) {
        __kabi_asm_gsim_gsi_30();
        {
            {
            }
            core::hint::unreachable_unchecked();
        }
    }
    set_bit(((msi) as i64), (((((&raw mut ((*(gsi_ctx)).msi).used)) as *mut u64)) as *mut u64));
    return result;
}

// source line 2224
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsi_alloc_evt_ring(mut props: *mut gsi_evt_ring_props, mut dev_hdl: u64, mut evt_ring_hdl: *mut u64) -> i32 {
    let mut evt_id: u64 = 0 as u64;
    let mut op: u32 = (0 as u32);
    let mut ev_ch_cmd: gsihal_reg_ee_n_ev_ch_cmd = core::mem::zeroed::<gsihal_reg_ee_n_ev_ch_cmd>();
    let mut ctx: *mut gsi_evt_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gsi_evt_ctx);
    let mut res: i32 = (0 as i32);
    let mut ee: i32 = 0 as i32;
    let mut flags: u64 = 0 as u64;
    if (!(!(gsi_ctx).is_null())) {
        { {
}
_printk(((b"\x013%s:%d gsi context not allocated\n\0".as_ptr()) as *const u8), ((b"gsi_alloc_evt_ring\0".as_ptr()) as *const u8), (2236 as i32)) };
        return ((8 as i32)).wrapping_neg();
    }
    if (((((!(!(props).is_null()))) || ((!(!(evt_ring_hdl).is_null()))))) || (((dev_hdl) != (((gsi_ctx) as u64))))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d bad params props=%pK dev_hdl=0x%lx evt_ring_hdl=%pK\n\0".as_ptr()) as *const u8), ((b"gsi_alloc_evt_ring\0".as_ptr()) as *const u8), (2242 as i32), props, dev_hdl, evt_ring_hdl);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d bad params props=%pK dev_hdl=0x%lx evt_ring_hdl=%pK\n\0".as_ptr()) as *const u8), ((b"gsi_alloc_evt_ring\0".as_ptr()) as *const u8), (2242 as i32), props, dev_hdl, evt_ring_hdl);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d bad params props=%pK dev_hdl=0x%lx evt_ring_hdl=%pK\n\0".as_ptr()) as *const u8), ((b"gsi_alloc_evt_ring\0".as_ptr()) as *const u8), (2242 as i32), props, dev_hdl, evt_ring_hdl);
                    }
                }
            }
        }
        return ((6 as i32)).wrapping_neg();
    }
    if (gsi_validate_evt_ring_props(props)) != 0 {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d invalid params\n\0".as_ptr()) as *const u8), ((b"gsi_alloc_evt_ring\0".as_ptr()) as *const u8), (2247 as i32));
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d invalid params\n\0".as_ptr()) as *const u8), ((b"gsi_alloc_evt_ring\0".as_ptr()) as *const u8), (2247 as i32));
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d invalid params\n\0".as_ptr()) as *const u8), ((b"gsi_alloc_evt_ring\0".as_ptr()) as *const u8), (2247 as i32));
                    }
                }
            }
        }
        return ((6 as i32)).wrapping_neg();
    }
    if (!((*(props)).evchid_valid)) {
        mutex_lock((((&raw mut (*(gsi_ctx)).mlock)) as *mut mutex));
        evt_id = find_first_zero_bit((((((&raw mut (*(gsi_ctx)).evt_bmap)) as *mut u64)) as *const u64), (64 as u64));
        if ((evt_id) == ((64 as u64))) {
            {
                { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d failed to alloc event ID\n\0".as_ptr()) as *const u8), ((b"gsi_alloc_evt_ring\0".as_ptr()) as *const u8), (2256 as i32));
 };
                if !(gsi_ctx).is_null() {
                    {
                        if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d failed to alloc event ID\n\0".as_ptr()) as *const u8), ((b"gsi_alloc_evt_ring\0".as_ptr()) as *const u8), (2256 as i32));
                        }
                    }
                    {
                        if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d failed to alloc event ID\n\0".as_ptr()) as *const u8), ((b"gsi_alloc_evt_ring\0".as_ptr()) as *const u8), (2256 as i32));
                        }
                    }
                }
            }
            mutex_unlock((((&raw mut (*(gsi_ctx)).mlock)) as *mut mutex));
            return ((4 as i32)).wrapping_neg();
        }
        set_bit(((evt_id) as i64), (((((&raw mut (*(gsi_ctx)).evt_bmap)) as *mut u64)) as *mut u64));
        mutex_unlock((((&raw mut (*(gsi_ctx)).mlock)) as *mut mutex));
    } else {
        evt_id = (((*(props)).evchid) as u64);
    }
    {
        {  };
        if !(gsi_ctx).is_null() {
            {
                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d Using %lu as virt evt id\n\0".as_ptr()) as *const u8), ((b"gsi_alloc_evt_ring\0".as_ptr()) as *const u8), (2265 as i32), evt_id);
                }
            }
            {
                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d Using %lu as virt evt id\n\0".as_ptr()) as *const u8), ((b"gsi_alloc_evt_ring\0".as_ptr()) as *const u8), (2265 as i32), evt_id);
                }
            }
        }
    }
    if (((*(props)).rp_update_addr) != ((0 as u64))) {
        {
            {  };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d Using DDR to read event RP for virt evt id: %lu\n\0".as_ptr()) as *const u8), ((b"gsi_alloc_evt_ring\0".as_ptr()) as *const u8), (2269 as i32), evt_id);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d Using DDR to read event RP for virt evt id: %lu\n\0".as_ptr()) as *const u8), ((b"gsi_alloc_evt_ring\0".as_ptr()) as *const u8), (2269 as i32), evt_id);
                    }
                }
            }
        }
        (*(props)).gsi_read_event_ring_rp = Some(gsi_read_event_ring_rp_ddr);
    } else {
        {
            {  };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d Using CONTEXT reg to read event RP for virt evt id: %lu\n\0".as_ptr()) as *const u8), ((b"gsi_alloc_evt_ring\0".as_ptr()) as *const u8), (2275 as i32), evt_id);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d Using CONTEXT reg to read event RP for virt evt id: %lu\n\0".as_ptr()) as *const u8), ((b"gsi_alloc_evt_ring\0".as_ptr()) as *const u8), (2275 as i32), evt_id);
                    }
                }
            }
        }
        (*(props)).gsi_read_event_ring_rp = Some(gsi_read_event_ring_rp_reg);
    }
    ctx = (((((((&raw mut (*(gsi_ctx)).evtr)) as *mut gsi_evt_ctx)).wrapping_offset((evt_id) as isize))) as *mut gsi_evt_ctx);
    memset(((ctx) as *mut core::ffi::c_void), (0 as i32), (304u64));
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (*(ctx)).mlock)) as *mut mutex), ((b"&ctx->mlock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    init_completion((((&raw mut (*(ctx)).compl)) as *mut completion));
    atomic_set((((&raw mut (*(ctx)).chan_ref_cnt)) as *mut atomic_t), (0 as i32));
    (*(ctx)).num_of_chan_allocated = (0 as u8);
    (*(ctx)).id = ((evt_id) as u8);
    mutex_lock((((&raw mut (*(gsi_ctx)).mlock)) as *mut mutex));
    if (((((*(props)).intf) == ((((2 as i32)) as u32)))) && ((((*(props)).intr) == ((0 as u32))))) {
        if (__gsi_pair_msi(ctx, props)) != 0 {
            {
                { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d evt_id=%lu failed to pair MSI\n\0".as_ptr()) as *const u8), ((b"gsi_alloc_evt_ring\0".as_ptr()) as *const u8), (2295 as i32), evt_id);
 };
                if !(gsi_ctx).is_null() {
                    {
                        if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d evt_id=%lu failed to pair MSI\n\0".as_ptr()) as *const u8), ((b"gsi_alloc_evt_ring\0".as_ptr()) as *const u8), (2295 as i32), evt_id);
                        }
                    }
                    {
                        if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d evt_id=%lu failed to pair MSI\n\0".as_ptr()) as *const u8), ((b"gsi_alloc_evt_ring\0".as_ptr()) as *const u8), (2295 as i32), evt_id);
                        }
                    }
                }
            }
            if (!((*(props)).evchid_valid)) {
                clear_bit(((evt_id) as i64), (((((&raw mut (*(gsi_ctx)).evt_bmap)) as *mut u64)) as *mut u64));
            }
            mutex_unlock((((&raw mut (*(gsi_ctx)).mlock)) as *mut mutex));
            return ((8 as i32)).wrapping_neg();
        }
        {
            {  };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d evt_id=%lu pair MSI succesful\n\0".as_ptr()) as *const u8), ((b"gsi_alloc_evt_ring\0".as_ptr()) as *const u8), (2301 as i32), evt_id);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d evt_id=%lu pair MSI succesful\n\0".as_ptr()) as *const u8), ((b"gsi_alloc_evt_ring\0".as_ptr()) as *const u8), (2301 as i32), evt_id);
                    }
                }
            }
        }
    }
    (*(ctx)).props = (*(props));
    ee = ((((*(gsi_ctx)).per).ee) as i32);
    (ev_ch_cmd).opcode = op;
    (ev_ch_cmd).chid = ((evt_id) as u32);
    gsihal_write_reg_n_fields((((47 as i32)) as u32), ((ee) as u32), (((((&raw mut (ev_ch_cmd))) as *mut gsihal_reg_ee_n_ev_ch_cmd)) as *const core::ffi::c_void));
    res = ((wait_for_completion_timeout((((&raw mut (*(ctx)).compl)) as *mut completion), (((1500 as i32)) as u64))) as i32);
    if ((res) == ((0 as i32))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d evt_id=%lu timed out\n\0".as_ptr()) as *const u8), ((b"gsi_alloc_evt_ring\0".as_ptr()) as *const u8), (2311 as i32), evt_id);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d evt_id=%lu timed out\n\0".as_ptr()) as *const u8), ((b"gsi_alloc_evt_ring\0".as_ptr()) as *const u8), (2311 as i32), evt_id);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d evt_id=%lu timed out\n\0".as_ptr()) as *const u8), ((b"gsi_alloc_evt_ring\0".as_ptr()) as *const u8), (2311 as i32), evt_id);
                    }
                }
            }
        }
        if (!((*(props)).evchid_valid)) {
            clear_bit(((evt_id) as i64), (((((&raw mut (*(gsi_ctx)).evt_bmap)) as *mut u64)) as *mut u64));
        }
        mutex_unlock((((&raw mut (*(gsi_ctx)).mlock)) as *mut mutex));
        return ((11 as i32)).wrapping_neg();
    }
    if (((*(ctx)).state) != ((((1 as i32)) as u32))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d evt_id=%lu allocation failed state=%u\n\0".as_ptr()) as *const u8), ((b"gsi_alloc_evt_ring\0".as_ptr()) as *const u8), (2320 as i32), evt_id, (*(ctx)).state);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d evt_id=%lu allocation failed state=%u\n\0".as_ptr()) as *const u8), ((b"gsi_alloc_evt_ring\0".as_ptr()) as *const u8), (2320 as i32), evt_id, (*(ctx)).state);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d evt_id=%lu allocation failed state=%u\n\0".as_ptr()) as *const u8), ((b"gsi_alloc_evt_ring\0".as_ptr()) as *const u8), (2320 as i32), evt_id, (*(ctx)).state);
                    }
                }
            }
        }
        if (!((*(props)).evchid_valid)) {
            clear_bit(((evt_id) as i64), (((((&raw mut (*(gsi_ctx)).evt_bmap)) as *mut u64)) as *mut u64));
        }
        mutex_unlock((((&raw mut (*(gsi_ctx)).mlock)) as *mut mutex));
        return ((4 as i32)).wrapping_neg();
    }
    gsi_program_evt_ring_ctx(props, ((evt_id) as u8), ((*(gsi_ctx)).per).ee);
    {
        spinlock_check((((&raw mut ((*(ctx)).ring).slock)) as *mut spinlock));
        (*((((&raw mut ((*(ctx)).ring).slock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
    }
    gsi_init_evt_ring(props, (((&raw mut (*(ctx)).ring)) as *mut gsi_ring_ctx));
    (*(ctx)).id = ((evt_id) as u8);
    (*(evt_ring_hdl)) = evt_id;
    atomic_inc((((&raw mut (*(gsi_ctx)).num_evt_ring)) as *mut atomic_t));
    if (((*(props)).intf) == ((((2 as i32)) as u32))) {
        gsi_prime_evt_ring(ctx);
    } else {
        if (((*(props)).intf) == ((((4 as i32)) as u32))) {
            gsi_prime_evt_ring_wdi(ctx);
        }
    }
    mutex_unlock((((&raw mut (*(gsi_ctx)).mlock)) as *mut mutex));
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(gsi_ctx)).slock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    if ((((*(gsi_ctx)).per).ver) >= ((((10 as i32)) as u32))) {
        gsihal_write_reg_nk((((133 as i32)) as u32), ((ee) as u32), gsihal_get_ch_reg_idx(((evt_id) as u32)), gsihal_get_ch_reg_mask(((evt_id) as u32)));
    } else {
        gsihal_write_reg_n((((20 as i32)) as u32), ((ee) as u32), (((((1 as i32)) << ((evt_id) as u32))) as u32));
    }
    if ((((*(gsi_ctx)).per).ver) >= ((((10 as i32)) as u32))) {
        if (((((*(props)).intf) != ((((2 as i32)) as u32)))) && ((((*(props)).intr) != ((0 as u32))))) {
            __gsi_config_ieob_irq_k(((((*(gsi_ctx)).per).ee) as i32), gsihal_get_ch_reg_idx(((evt_id) as u32)), gsihal_get_ch_reg_mask(((evt_id) as u32)), (0 as u32));
        } else {
            __gsi_config_ieob_irq_k(((((*(gsi_ctx)).per).ee) as i32), gsihal_get_ch_reg_idx(((evt_id) as u32)), gsihal_get_ch_reg_mask(((evt_id) as u32)), (((!((0 as i32)))) as u32));
        }
    } else {
        if (((((*(props)).intf) != ((((2 as i32)) as u32)))) && ((((*(props)).intr) != ((0 as u32))))) {
            __gsi_config_ieob_irq(((((*(gsi_ctx)).per).ee) as i32), (((((1 as i32)) << ((evt_id) as u32))) as u32), (0 as u32));
        } else {
            __gsi_config_ieob_irq(((((*(gsi_ctx)).per).ee) as i32), (((((1 as i32)) << (((((*(ctx)).id) as i32)) as u32))) as u32), (((!((0 as i32)))) as u32));
        }
    }
    spin_unlock_irqrestore((((&raw mut (*(gsi_ctx)).slock)) as *mut spinlock), flags);
    return (0 as i32);
}

// source line 2375
unsafe extern "C" fn __gsi_write_evt_ring_scratch(mut evt_ring_hdl: u64, mut val: gsi_evt_scratch) {
    gsihal_write_reg_nk((((48 as i32)) as u32), ((*(gsi_ctx)).per).ee, ((evt_ring_hdl) as u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (val).data)) as *mut __anon_rec_2bdd2144bd9e)).word1)) as *const u32));
    gsihal_write_reg_nk((((49 as i32)) as u32), ((*(gsi_ctx)).per).ee, ((evt_ring_hdl) as u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (val).data)) as *mut __anon_rec_2bdd2144bd9e)).word2)) as *const u32));
}

// source line 2384
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsi_write_evt_ring_scratch(mut evt_ring_hdl: u64, mut val: gsi_evt_scratch) -> i32 {
    let mut ctx: *mut gsi_evt_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gsi_evt_ctx);
    if (!(!(gsi_ctx).is_null())) {
        { {
}
_printk(((b"\x013%s:%d gsi context not allocated\n\0".as_ptr()) as *const u8), ((b"gsi_write_evt_ring_scratch\0".as_ptr()) as *const u8), (2390 as i32)) };
        return ((8 as i32)).wrapping_neg();
    }
    if ((evt_ring_hdl) >= ((((*(gsi_ctx)).max_ev) as u64))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d bad params evt_ring_hdl=%lu\n\0".as_ptr()) as *const u8), ((b"gsi_write_evt_ring_scratch\0".as_ptr()) as *const u8), (2395 as i32), evt_ring_hdl);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d bad params evt_ring_hdl=%lu\n\0".as_ptr()) as *const u8), ((b"gsi_write_evt_ring_scratch\0".as_ptr()) as *const u8), (2395 as i32), evt_ring_hdl);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d bad params evt_ring_hdl=%lu\n\0".as_ptr()) as *const u8), ((b"gsi_write_evt_ring_scratch\0".as_ptr()) as *const u8), (2395 as i32), evt_ring_hdl);
                    }
                }
            }
        }
        return ((6 as i32)).wrapping_neg();
    }
    ctx = (((((((&raw mut (*(gsi_ctx)).evtr)) as *mut gsi_evt_ctx)).wrapping_offset((evt_ring_hdl) as isize))) as *mut gsi_evt_ctx);
    if (((*(ctx)).state) != ((((1 as i32)) as u32))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d bad state %d\n\0".as_ptr()) as *const u8), ((b"gsi_write_evt_ring_scratch\0".as_ptr()) as *const u8), (2403 as i32), ((*((((&raw mut (*(gsi_ctx)).evtr)) as *mut gsi_evt_ctx)).wrapping_offset((evt_ring_hdl) as isize))).state);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d bad state %d\n\0".as_ptr()) as *const u8), ((b"gsi_write_evt_ring_scratch\0".as_ptr()) as *const u8), (2403 as i32), ((*((((&raw mut (*(gsi_ctx)).evtr)) as *mut gsi_evt_ctx)).wrapping_offset((evt_ring_hdl) as isize))).state);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d bad state %d\n\0".as_ptr()) as *const u8), ((b"gsi_write_evt_ring_scratch\0".as_ptr()) as *const u8), (2403 as i32), ((*((((&raw mut (*(gsi_ctx)).evtr)) as *mut gsi_evt_ctx)).wrapping_offset((evt_ring_hdl) as isize))).state);
                    }
                }
            }
        }
        return ((7 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(ctx)).mlock)) as *mut mutex));
    (*(ctx)).scratch = val;
    __gsi_write_evt_ring_scratch(evt_ring_hdl, val);
    mutex_unlock((((&raw mut (*(ctx)).mlock)) as *mut mutex));
    return (0 as i32);
}

// source line 2416
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsi_dealloc_evt_ring(mut evt_ring_hdl: u64) -> i32 {
    let mut ev_ch_cmd: gsihal_reg_ee_n_ev_ch_cmd = core::mem::zeroed::<gsihal_reg_ee_n_ev_ch_cmd>();
    let mut op: u32 = (((10 as i32)) as u32);
    let mut ctx: *mut gsi_evt_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gsi_evt_ctx);
    let mut res: i32 = (0 as i32);
    let mut msi: u32 = 0 as u32;
    if (!(!(gsi_ctx).is_null())) {
        { {
}
_printk(((b"\x013%s:%d gsi context not allocated\n\0".as_ptr()) as *const u8), ((b"gsi_dealloc_evt_ring\0".as_ptr()) as *const u8), (2425 as i32)) };
        return ((8 as i32)).wrapping_neg();
    }
    if ((((evt_ring_hdl) >= ((((*(gsi_ctx)).max_ev) as u64)))) || (((evt_ring_hdl) >= ((((31 as i32)) as u64))))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d bad params evt_ring_hdl=%lu\n\0".as_ptr()) as *const u8), ((b"gsi_dealloc_evt_ring\0".as_ptr()) as *const u8), (2431 as i32), evt_ring_hdl);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d bad params evt_ring_hdl=%lu\n\0".as_ptr()) as *const u8), ((b"gsi_dealloc_evt_ring\0".as_ptr()) as *const u8), (2431 as i32), evt_ring_hdl);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d bad params evt_ring_hdl=%lu\n\0".as_ptr()) as *const u8), ((b"gsi_dealloc_evt_ring\0".as_ptr()) as *const u8), (2431 as i32), evt_ring_hdl);
                    }
                }
            }
        }
        return ((6 as i32)).wrapping_neg();
    }
    ctx = (((((((&raw mut (*(gsi_ctx)).evtr)) as *mut gsi_evt_ctx)).wrapping_offset((evt_ring_hdl) as isize))) as *mut gsi_evt_ctx);
    if (atomic_read((((((&raw mut (*(ctx)).chan_ref_cnt)) as *mut atomic_t)) as *const atomic_t))) != 0 {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d %d channels still using this event ring\n\0".as_ptr()) as *const u8), ((b"gsi_dealloc_evt_ring\0".as_ptr()) as *const u8), (2439 as i32), atomic_read((((((&raw mut (*(ctx)).chan_ref_cnt)) as *mut atomic_t)) as *const atomic_t)));
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d %d channels still using this event ring\n\0".as_ptr()) as *const u8), ((b"gsi_dealloc_evt_ring\0".as_ptr()) as *const u8), (2439 as i32), atomic_read((((((&raw mut (*(ctx)).chan_ref_cnt)) as *mut atomic_t)) as *const atomic_t)));
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d %d channels still using this event ring\n\0".as_ptr()) as *const u8), ((b"gsi_dealloc_evt_ring\0".as_ptr()) as *const u8), (2439 as i32), atomic_read((((((&raw mut (*(ctx)).chan_ref_cnt)) as *mut atomic_t)) as *const atomic_t)));
                    }
                }
            }
        }
        return ((7 as i32)).wrapping_neg();
    }
    if (((*(ctx)).state) != ((((1 as i32)) as u32))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d bad state %d\n\0".as_ptr()) as *const u8), ((b"gsi_dealloc_evt_ring\0".as_ptr()) as *const u8), (2444 as i32), (*(ctx)).state);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d bad state %d\n\0".as_ptr()) as *const u8), ((b"gsi_dealloc_evt_ring\0".as_ptr()) as *const u8), (2444 as i32), (*(ctx)).state);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d bad state %d\n\0".as_ptr()) as *const u8), ((b"gsi_dealloc_evt_ring\0".as_ptr()) as *const u8), (2444 as i32), (*(ctx)).state);
                    }
                }
            }
        }
        return ((7 as i32)).wrapping_neg();
    }
    if ((((((*(ctx)).props).intf) == ((((2 as i32)) as u32)))) && (((((*(ctx)).props).intr) == ((0 as u32))))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d Interrupt dereg for msi_irq = %d\n\0".as_ptr()) as *const u8), ((b"gsi_dealloc_evt_ring\0".as_ptr()) as *const u8), (2451 as i32), ((*(ctx)).props).msi_irq);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d Interrupt dereg for msi_irq = %d\n\0".as_ptr()) as *const u8), ((b"gsi_dealloc_evt_ring\0".as_ptr()) as *const u8), (2451 as i32), ((*(ctx)).props).msi_irq);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d Interrupt dereg for msi_irq = %d\n\0".as_ptr()) as *const u8), ((b"gsi_dealloc_evt_ring\0".as_ptr()) as *const u8), (2451 as i32), ((*(ctx)).props).msi_irq);
                    }
                }
            }
        }
        {
            msi = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = msi; let __nv = (__old).wrapping_add(1); msi = __nv; __old }; }
                if !(((msi) < (((*(gsi_ctx)).msi).num))) { break '__kf_loop_1; }
                if ((((*((((&raw mut ((*(gsi_ctx)).msi).msg)) as *mut msi_msg)).wrapping_offset((msi) as isize))).data) == (((*(ctx)).props).intvec)) {
                    mutex_lock((((&raw mut (*(gsi_ctx)).mlock)) as *mut mutex));
                    clear_bit(((msi) as i64), (((((&raw mut ((*(gsi_ctx)).msi).used)) as *mut u64)) as *mut u64));
                    (*((((&raw mut ((*(gsi_ctx)).msi).evt)) as *mut u32)).wrapping_offset((msi) as isize)) = (0 as u32);
                    clear_bit(((evt_ring_hdl) as i64), (((((&raw mut ((*(gsi_ctx)).msi).mask)) as *mut u64)) as *mut u64));
                    mutex_unlock((((&raw mut (*(gsi_ctx)).mlock)) as *mut mutex));
                }
            }
        }
    }
    mutex_lock((((&raw mut (*(gsi_ctx)).mlock)) as *mut mutex));
    reinit_completion((((&raw mut (*(ctx)).compl)) as *mut completion));
    (ev_ch_cmd).chid = ((evt_ring_hdl) as u32);
    (ev_ch_cmd).opcode = op;
    gsihal_write_reg_n_fields((((47 as i32)) as u32), ((*(gsi_ctx)).per).ee, (((((&raw mut (ev_ch_cmd))) as *mut gsihal_reg_ee_n_ev_ch_cmd)) as *const core::ffi::c_void));
    res = ((wait_for_completion_timeout((((&raw mut (*(ctx)).compl)) as *mut completion), (((1500 as i32)) as u64))) as i32);
    if ((res) == ((0 as i32))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d evt_id=%lu timed out\n\0".as_ptr()) as *const u8), ((b"gsi_dealloc_evt_ring\0".as_ptr()) as *const u8), (2472 as i32), evt_ring_hdl);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d evt_id=%lu timed out\n\0".as_ptr()) as *const u8), ((b"gsi_dealloc_evt_ring\0".as_ptr()) as *const u8), (2472 as i32), evt_ring_hdl);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d evt_id=%lu timed out\n\0".as_ptr()) as *const u8), ((b"gsi_dealloc_evt_ring\0".as_ptr()) as *const u8), (2472 as i32), evt_ring_hdl);
                    }
                }
            }
        }
        mutex_unlock((((&raw mut (*(gsi_ctx)).mlock)) as *mut mutex));
        return ((11 as i32)).wrapping_neg();
    }
    if (((*(ctx)).state) != ((0 as u32))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d evt_id=%lu unexpected state=%u\n\0".as_ptr()) as *const u8), ((b"gsi_dealloc_evt_ring\0".as_ptr()) as *const u8), (2479 as i32), evt_ring_hdl, (*(ctx)).state);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d evt_id=%lu unexpected state=%u\n\0".as_ptr()) as *const u8), ((b"gsi_dealloc_evt_ring\0".as_ptr()) as *const u8), (2479 as i32), evt_ring_hdl, (*(ctx)).state);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d evt_id=%lu unexpected state=%u\n\0".as_ptr()) as *const u8), ((b"gsi_dealloc_evt_ring\0".as_ptr()) as *const u8), (2479 as i32), evt_ring_hdl, (*(ctx)).state);
                    }
                }
            }
        }
        {
            __kabi_asm_gsim_gsi_31();
            {
                {
                }
                core::hint::unreachable_unchecked();
            }
        }
    }
    mutex_unlock((((&raw mut (*(gsi_ctx)).mlock)) as *mut mutex));
    if (!(((*(ctx)).props).evchid_valid)) {
        mutex_lock((((&raw mut (*(gsi_ctx)).mlock)) as *mut mutex));
        clear_bit(((evt_ring_hdl) as i64), (((((&raw mut (*(gsi_ctx)).evt_bmap)) as *mut u64)) as *mut u64));
        mutex_unlock((((&raw mut (*(gsi_ctx)).mlock)) as *mut mutex));
    }
    atomic_dec((((&raw mut (*(gsi_ctx)).num_evt_ring)) as *mut atomic_t));
    return (0 as i32);
}

// source line 2499
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsi_query_evt_ring_db_addr(mut evt_ring_hdl: u64, mut db_addr_wp_lsb: *mut u32, mut db_addr_wp_msb: *mut u32) -> i32 {
    let mut ctx: *mut gsi_evt_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gsi_evt_ctx);
    if (!(!(gsi_ctx).is_null())) {
        { {
}
_printk(((b"\x013%s:%d gsi context not allocated\n\0".as_ptr()) as *const u8), ((b"gsi_query_evt_ring_db_addr\0".as_ptr()) as *const u8), (2505 as i32)) };
        return ((8 as i32)).wrapping_neg();
    }
    if (((!(!(db_addr_wp_msb).is_null()))) || ((!(!(db_addr_wp_lsb).is_null())))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d bad params msb=%pK lsb=%pK\n\0".as_ptr()) as *const u8), ((b"gsi_query_evt_ring_db_addr\0".as_ptr()) as *const u8), (2511 as i32), db_addr_wp_msb, db_addr_wp_lsb);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d bad params msb=%pK lsb=%pK\n\0".as_ptr()) as *const u8), ((b"gsi_query_evt_ring_db_addr\0".as_ptr()) as *const u8), (2511 as i32), db_addr_wp_msb, db_addr_wp_lsb);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d bad params msb=%pK lsb=%pK\n\0".as_ptr()) as *const u8), ((b"gsi_query_evt_ring_db_addr\0".as_ptr()) as *const u8), (2511 as i32), db_addr_wp_msb, db_addr_wp_lsb);
                    }
                }
            }
        }
        return ((6 as i32)).wrapping_neg();
    }
    if ((evt_ring_hdl) >= ((((*(gsi_ctx)).max_ev) as u64))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d bad params evt_ring_hdl=%lu\n\0".as_ptr()) as *const u8), ((b"gsi_query_evt_ring_db_addr\0".as_ptr()) as *const u8), (2516 as i32), evt_ring_hdl);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d bad params evt_ring_hdl=%lu\n\0".as_ptr()) as *const u8), ((b"gsi_query_evt_ring_db_addr\0".as_ptr()) as *const u8), (2516 as i32), evt_ring_hdl);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d bad params evt_ring_hdl=%lu\n\0".as_ptr()) as *const u8), ((b"gsi_query_evt_ring_db_addr\0".as_ptr()) as *const u8), (2516 as i32), evt_ring_hdl);
                    }
                }
            }
        }
        return ((6 as i32)).wrapping_neg();
    }
    ctx = (((((((&raw mut (*(gsi_ctx)).evtr)) as *mut gsi_evt_ctx)).wrapping_offset((evt_ring_hdl) as isize))) as *mut gsi_evt_ctx);
    if (((*(ctx)).state) != ((((1 as i32)) as u32))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d bad state %d\n\0".as_ptr()) as *const u8), ((b"gsi_query_evt_ring_db_addr\0".as_ptr()) as *const u8), (2524 as i32), ((*((((&raw mut (*(gsi_ctx)).evtr)) as *mut gsi_evt_ctx)).wrapping_offset((evt_ring_hdl) as isize))).state);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d bad state %d\n\0".as_ptr()) as *const u8), ((b"gsi_query_evt_ring_db_addr\0".as_ptr()) as *const u8), (2524 as i32), ((*((((&raw mut (*(gsi_ctx)).evtr)) as *mut gsi_evt_ctx)).wrapping_offset((evt_ring_hdl) as isize))).state);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d bad state %d\n\0".as_ptr()) as *const u8), ((b"gsi_query_evt_ring_db_addr\0".as_ptr()) as *const u8), (2524 as i32), ((*((((&raw mut (*(gsi_ctx)).evtr)) as *mut gsi_evt_ctx)).wrapping_offset((evt_ring_hdl) as isize))).state);
                    }
                }
            }
        }
        return ((7 as i32)).wrapping_neg();
    }
    (*(db_addr_wp_lsb)) = ((((((*(gsi_ctx)).per).phys_addr).wrapping_add(((gsihal_get_reg_nk_ofst((((17 as i32)) as u32), ((*(gsi_ctx)).per).ee, ((evt_ring_hdl) as u32))) as u64)))) as u32);
    (*(db_addr_wp_msb)) = ((((((*(gsi_ctx)).per).phys_addr).wrapping_add(((gsihal_get_reg_nk_ofst((((46 as i32)) as u32), ((*(gsi_ctx)).per).ee, ((evt_ring_hdl) as u32))) as u64)))) as u32);
    return (0 as i32);
}

// source line 2538
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsi_ring_evt_ring_db(mut evt_ring_hdl: u64, mut value: u64) -> i32 {
    let mut ctx: *mut gsi_evt_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gsi_evt_ctx);
    if (!(!(gsi_ctx).is_null())) {
        { {
}
_printk(((b"\x013%s:%d gsi context not allocated\n\0".as_ptr()) as *const u8), ((b"gsi_ring_evt_ring_db\0".as_ptr()) as *const u8), (2543 as i32)) };
        return ((8 as i32)).wrapping_neg();
    }
    if ((evt_ring_hdl) >= ((((*(gsi_ctx)).max_ev) as u64))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d bad params evt_ring_hdl=%lu\n\0".as_ptr()) as *const u8), ((b"gsi_ring_evt_ring_db\0".as_ptr()) as *const u8), (2548 as i32), evt_ring_hdl);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d bad params evt_ring_hdl=%lu\n\0".as_ptr()) as *const u8), ((b"gsi_ring_evt_ring_db\0".as_ptr()) as *const u8), (2548 as i32), evt_ring_hdl);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d bad params evt_ring_hdl=%lu\n\0".as_ptr()) as *const u8), ((b"gsi_ring_evt_ring_db\0".as_ptr()) as *const u8), (2548 as i32), evt_ring_hdl);
                    }
                }
            }
        }
        return ((6 as i32)).wrapping_neg();
    }
    ctx = (((((((&raw mut (*(gsi_ctx)).evtr)) as *mut gsi_evt_ctx)).wrapping_offset((evt_ring_hdl) as isize))) as *mut gsi_evt_ctx);
    if (((*(ctx)).state) != ((((1 as i32)) as u32))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d bad state %d\n\0".as_ptr()) as *const u8), ((b"gsi_ring_evt_ring_db\0".as_ptr()) as *const u8), (2556 as i32), ((*((((&raw mut (*(gsi_ctx)).evtr)) as *mut gsi_evt_ctx)).wrapping_offset((evt_ring_hdl) as isize))).state);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d bad state %d\n\0".as_ptr()) as *const u8), ((b"gsi_ring_evt_ring_db\0".as_ptr()) as *const u8), (2556 as i32), ((*((((&raw mut (*(gsi_ctx)).evtr)) as *mut gsi_evt_ctx)).wrapping_offset((evt_ring_hdl) as isize))).state);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d bad state %d\n\0".as_ptr()) as *const u8), ((b"gsi_ring_evt_ring_db\0".as_ptr()) as *const u8), (2556 as i32), ((*((((&raw mut (*(gsi_ctx)).evtr)) as *mut gsi_evt_ctx)).wrapping_offset((evt_ring_hdl) as isize))).state);
                    }
                }
            }
        }
        return ((7 as i32)).wrapping_neg();
    }
    ((*(ctx)).ring).wp_local = value;
    gsi_ring_evt_doorbell(ctx);
    return (0 as i32);
}

// source line 2567
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsi_ring_ch_ring_db(mut chan_hdl: u64, mut value: u64) -> i32 {
    let mut ctx: *mut gsi_chan_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gsi_chan_ctx);
    if (!(!(gsi_ctx).is_null())) {
        { {
}
_printk(((b"\x013%s:%d gsi context not allocated\n\0".as_ptr()) as *const u8), ((b"gsi_ring_ch_ring_db\0".as_ptr()) as *const u8), (2572 as i32)) };
        return ((8 as i32)).wrapping_neg();
    }
    if ((chan_hdl) >= ((((*(gsi_ctx)).max_ch) as u64))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d bad chan_hdl=%lu\n\0".as_ptr()) as *const u8), ((b"gsi_ring_ch_ring_db\0".as_ptr()) as *const u8), (2577 as i32), chan_hdl);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d bad chan_hdl=%lu\n\0".as_ptr()) as *const u8), ((b"gsi_ring_ch_ring_db\0".as_ptr()) as *const u8), (2577 as i32), chan_hdl);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d bad chan_hdl=%lu\n\0".as_ptr()) as *const u8), ((b"gsi_ring_ch_ring_db\0".as_ptr()) as *const u8), (2577 as i32), chan_hdl);
                    }
                }
            }
        }
        return ((6 as i32)).wrapping_neg();
    }
    ctx = (((((((&raw mut (*(gsi_ctx)).chan)) as *mut gsi_chan_ctx)).wrapping_offset((chan_hdl) as isize))) as *mut gsi_chan_ctx);
    if (((*(ctx)).state) != ((((2 as i32)) as u32))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d bad state %d\n\0".as_ptr()) as *const u8), ((b"gsi_ring_ch_ring_db\0".as_ptr()) as *const u8), (2584 as i32), (*(ctx)).state);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d bad state %d\n\0".as_ptr()) as *const u8), ((b"gsi_ring_ch_ring_db\0".as_ptr()) as *const u8), (2584 as i32), (*(ctx)).state);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d bad state %d\n\0".as_ptr()) as *const u8), ((b"gsi_ring_ch_ring_db\0".as_ptr()) as *const u8), (2584 as i32), (*(ctx)).state);
                    }
                }
            }
        }
        return ((7 as i32)).wrapping_neg();
    }
    ((*(ctx)).ring).wp_local = value;
    gsihal_write_reg_nk((((50 as i32)) as u32), ((*(gsi_ctx)).per).ee, ((((*(ctx)).props).ch_id) as u32), ((((((((*(ctx)).ring).wp_local) & ((18446744069414584320 as u64)))) >> (((32 as i32)) as u32))) as u32));
    gsi_ring_chan_doorbell(ctx);
    return (0 as i32);
}

// source line 2600
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsi_reset_evt_ring(mut evt_ring_hdl: u64) -> i32 {
    let mut ev_ch_cmd: gsihal_reg_ee_n_ev_ch_cmd = core::mem::zeroed::<gsihal_reg_ee_n_ev_ch_cmd>();
    let mut op: u32 = (((9 as i32)) as u32);
    let mut ctx: *mut gsi_evt_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gsi_evt_ctx);
    let mut res: i32 = 0 as i32;
    if (!(!(gsi_ctx).is_null())) {
        { {
}
_printk(((b"\x013%s:%d gsi context not allocated\n\0".as_ptr()) as *const u8), ((b"gsi_reset_evt_ring\0".as_ptr()) as *const u8), (2608 as i32)) };
        return ((8 as i32)).wrapping_neg();
    }
    if ((evt_ring_hdl) >= ((((*(gsi_ctx)).max_ev) as u64))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d bad params evt_ring_hdl=%lu\n\0".as_ptr()) as *const u8), ((b"gsi_reset_evt_ring\0".as_ptr()) as *const u8), (2613 as i32), evt_ring_hdl);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d bad params evt_ring_hdl=%lu\n\0".as_ptr()) as *const u8), ((b"gsi_reset_evt_ring\0".as_ptr()) as *const u8), (2613 as i32), evt_ring_hdl);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d bad params evt_ring_hdl=%lu\n\0".as_ptr()) as *const u8), ((b"gsi_reset_evt_ring\0".as_ptr()) as *const u8), (2613 as i32), evt_ring_hdl);
                    }
                }
            }
        }
        return ((6 as i32)).wrapping_neg();
    }
    ctx = (((((((&raw mut (*(gsi_ctx)).evtr)) as *mut gsi_evt_ctx)).wrapping_offset((evt_ring_hdl) as isize))) as *mut gsi_evt_ctx);
    if (((*(ctx)).state) != ((((1 as i32)) as u32))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d bad state %d\n\0".as_ptr()) as *const u8), ((b"gsi_reset_evt_ring\0".as_ptr()) as *const u8), (2620 as i32), (*(ctx)).state);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d bad state %d\n\0".as_ptr()) as *const u8), ((b"gsi_reset_evt_ring\0".as_ptr()) as *const u8), (2620 as i32), (*(ctx)).state);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d bad state %d\n\0".as_ptr()) as *const u8), ((b"gsi_reset_evt_ring\0".as_ptr()) as *const u8), (2620 as i32), (*(ctx)).state);
                    }
                }
            }
        }
        return ((7 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(gsi_ctx)).mlock)) as *mut mutex));
    reinit_completion((((&raw mut (*(ctx)).compl)) as *mut completion));
    (ev_ch_cmd).chid = ((evt_ring_hdl) as u32);
    (ev_ch_cmd).opcode = op;
    gsihal_write_reg_n_fields((((47 as i32)) as u32), ((*(gsi_ctx)).per).ee, (((((&raw mut (ev_ch_cmd))) as *mut gsihal_reg_ee_n_ev_ch_cmd)) as *const core::ffi::c_void));
    res = ((wait_for_completion_timeout((((&raw mut (*(ctx)).compl)) as *mut completion), (((1500 as i32)) as u64))) as i32);
    if ((res) == ((0 as i32))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d evt_id=%lu timed out\n\0".as_ptr()) as *const u8), ((b"gsi_reset_evt_ring\0".as_ptr()) as *const u8), (2632 as i32), evt_ring_hdl);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d evt_id=%lu timed out\n\0".as_ptr()) as *const u8), ((b"gsi_reset_evt_ring\0".as_ptr()) as *const u8), (2632 as i32), evt_ring_hdl);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d evt_id=%lu timed out\n\0".as_ptr()) as *const u8), ((b"gsi_reset_evt_ring\0".as_ptr()) as *const u8), (2632 as i32), evt_ring_hdl);
                    }
                }
            }
        }
        mutex_unlock((((&raw mut (*(gsi_ctx)).mlock)) as *mut mutex));
        return ((11 as i32)).wrapping_neg();
    }
    if (((*(ctx)).state) != ((((1 as i32)) as u32))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d evt_id=%lu unexpected state=%u\n\0".as_ptr()) as *const u8), ((b"gsi_reset_evt_ring\0".as_ptr()) as *const u8), (2639 as i32), evt_ring_hdl, (*(ctx)).state);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d evt_id=%lu unexpected state=%u\n\0".as_ptr()) as *const u8), ((b"gsi_reset_evt_ring\0".as_ptr()) as *const u8), (2639 as i32), evt_ring_hdl, (*(ctx)).state);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d evt_id=%lu unexpected state=%u\n\0".as_ptr()) as *const u8), ((b"gsi_reset_evt_ring\0".as_ptr()) as *const u8), (2639 as i32), evt_ring_hdl, (*(ctx)).state);
                    }
                }
            }
        }
        {
            __kabi_asm_gsim_gsi_32();
            {
                {
                }
                core::hint::unreachable_unchecked();
            }
        }
    }
    gsi_program_evt_ring_ctx((((&raw mut (*(ctx)).props)) as *mut gsi_evt_ring_props), ((evt_ring_hdl) as u8), ((*(gsi_ctx)).per).ee);
    gsi_init_evt_ring((((&raw mut (*(ctx)).props)) as *mut gsi_evt_ring_props), (((&raw mut (*(ctx)).ring)) as *mut gsi_ring_ctx));
    __gsi_write_evt_ring_scratch(evt_ring_hdl, (*(ctx)).scratch);
    if ((((*(ctx)).props).intf) == ((((2 as i32)) as u32))) {
        gsi_prime_evt_ring(ctx);
    }
    if ((((*(ctx)).props).intf) == ((((4 as i32)) as u32))) {
        gsi_prime_evt_ring_wdi(ctx);
    }
    mutex_unlock((((&raw mut (*(gsi_ctx)).mlock)) as *mut mutex));
    return (0 as i32);
}

// source line 2663
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsi_get_evt_ring_cfg(mut evt_ring_hdl: u64, mut props: *mut gsi_evt_ring_props, mut scr: *mut gsi_evt_scratch) -> i32 {
    let mut ctx: *mut gsi_evt_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gsi_evt_ctx);
    if (!(!(gsi_ctx).is_null())) {
        { {
}
_printk(((b"\x013%s:%d gsi context not allocated\n\0".as_ptr()) as *const u8), ((b"gsi_get_evt_ring_cfg\0".as_ptr()) as *const u8), (2669 as i32)) };
        return ((8 as i32)).wrapping_neg();
    }
    if (((!(!(props).is_null()))) || ((!(!(scr).is_null())))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d bad params props=%pK scr=%pK\n\0".as_ptr()) as *const u8), ((b"gsi_get_evt_ring_cfg\0".as_ptr()) as *const u8), (2674 as i32), props, scr);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d bad params props=%pK scr=%pK\n\0".as_ptr()) as *const u8), ((b"gsi_get_evt_ring_cfg\0".as_ptr()) as *const u8), (2674 as i32), props, scr);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d bad params props=%pK scr=%pK\n\0".as_ptr()) as *const u8), ((b"gsi_get_evt_ring_cfg\0".as_ptr()) as *const u8), (2674 as i32), props, scr);
                    }
                }
            }
        }
        return ((6 as i32)).wrapping_neg();
    }
    if ((evt_ring_hdl) >= ((((*(gsi_ctx)).max_ev) as u64))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d bad params evt_ring_hdl=%lu\n\0".as_ptr()) as *const u8), ((b"gsi_get_evt_ring_cfg\0".as_ptr()) as *const u8), (2679 as i32), evt_ring_hdl);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d bad params evt_ring_hdl=%lu\n\0".as_ptr()) as *const u8), ((b"gsi_get_evt_ring_cfg\0".as_ptr()) as *const u8), (2679 as i32), evt_ring_hdl);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d bad params evt_ring_hdl=%lu\n\0".as_ptr()) as *const u8), ((b"gsi_get_evt_ring_cfg\0".as_ptr()) as *const u8), (2679 as i32), evt_ring_hdl);
                    }
                }
            }
        }
        return ((6 as i32)).wrapping_neg();
    }
    ctx = (((((((&raw mut (*(gsi_ctx)).evtr)) as *mut gsi_evt_ctx)).wrapping_offset((evt_ring_hdl) as isize))) as *mut gsi_evt_ctx);
    if (((*(ctx)).state) == ((0 as u32))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d bad state %d\n\0".as_ptr()) as *const u8), ((b"gsi_get_evt_ring_cfg\0".as_ptr()) as *const u8), (2686 as i32), (*(ctx)).state);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d bad state %d\n\0".as_ptr()) as *const u8), ((b"gsi_get_evt_ring_cfg\0".as_ptr()) as *const u8), (2686 as i32), (*(ctx)).state);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d bad state %d\n\0".as_ptr()) as *const u8), ((b"gsi_get_evt_ring_cfg\0".as_ptr()) as *const u8), (2686 as i32), (*(ctx)).state);
                    }
                }
            }
        }
        return ((7 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(ctx)).mlock)) as *mut mutex));
    (*(props)) = (*(ctx)).props;
    (*(scr)) = (*(ctx)).scratch;
    mutex_unlock((((&raw mut (*(ctx)).mlock)) as *mut mutex));
    return (0 as i32);
}

// source line 2699
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsi_set_evt_ring_cfg(mut evt_ring_hdl: u64, mut props: *mut gsi_evt_ring_props, mut scr: *mut gsi_evt_scratch) -> i32 {
    let mut ctx: *mut gsi_evt_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gsi_evt_ctx);
    if (!(!(gsi_ctx).is_null())) {
        { {
}
_printk(((b"\x013%s:%d gsi context not allocated\n\0".as_ptr()) as *const u8), ((b"gsi_set_evt_ring_cfg\0".as_ptr()) as *const u8), (2705 as i32)) };
        return ((8 as i32)).wrapping_neg();
    }
    if (((!(!(props).is_null()))) || ((gsi_validate_evt_ring_props(props)) != 0)) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d bad params props=%pK\n\0".as_ptr()) as *const u8), ((b"gsi_set_evt_ring_cfg\0".as_ptr()) as *const u8), (2710 as i32), props);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d bad params props=%pK\n\0".as_ptr()) as *const u8), ((b"gsi_set_evt_ring_cfg\0".as_ptr()) as *const u8), (2710 as i32), props);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d bad params props=%pK\n\0".as_ptr()) as *const u8), ((b"gsi_set_evt_ring_cfg\0".as_ptr()) as *const u8), (2710 as i32), props);
                    }
                }
            }
        }
        return ((6 as i32)).wrapping_neg();
    }
    if ((evt_ring_hdl) >= ((((*(gsi_ctx)).max_ev) as u64))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d bad params evt_ring_hdl=%lu\n\0".as_ptr()) as *const u8), ((b"gsi_set_evt_ring_cfg\0".as_ptr()) as *const u8), (2715 as i32), evt_ring_hdl);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d bad params evt_ring_hdl=%lu\n\0".as_ptr()) as *const u8), ((b"gsi_set_evt_ring_cfg\0".as_ptr()) as *const u8), (2715 as i32), evt_ring_hdl);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d bad params evt_ring_hdl=%lu\n\0".as_ptr()) as *const u8), ((b"gsi_set_evt_ring_cfg\0".as_ptr()) as *const u8), (2715 as i32), evt_ring_hdl);
                    }
                }
            }
        }
        return ((6 as i32)).wrapping_neg();
    }
    ctx = (((((((&raw mut (*(gsi_ctx)).evtr)) as *mut gsi_evt_ctx)).wrapping_offset((evt_ring_hdl) as isize))) as *mut gsi_evt_ctx);
    if (((*(ctx)).state) != ((((1 as i32)) as u32))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d bad state %d\n\0".as_ptr()) as *const u8), ((b"gsi_set_evt_ring_cfg\0".as_ptr()) as *const u8), (2722 as i32), (*(ctx)).state);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d bad state %d\n\0".as_ptr()) as *const u8), ((b"gsi_set_evt_ring_cfg\0".as_ptr()) as *const u8), (2722 as i32), (*(ctx)).state);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d bad state %d\n\0".as_ptr()) as *const u8), ((b"gsi_set_evt_ring_cfg\0".as_ptr()) as *const u8), (2722 as i32), (*(ctx)).state);
                    }
                }
            }
        }
        return ((7 as i32)).wrapping_neg();
    }
    if ((((((*(ctx)).props).exclusive) as i32)) != ((((*(props)).exclusive) as i32))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d changing immutable fields not supported\n\0".as_ptr()) as *const u8), ((b"gsi_set_evt_ring_cfg\0".as_ptr()) as *const u8), (2727 as i32));
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d changing immutable fields not supported\n\0".as_ptr()) as *const u8), ((b"gsi_set_evt_ring_cfg\0".as_ptr()) as *const u8), (2727 as i32));
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d changing immutable fields not supported\n\0".as_ptr()) as *const u8), ((b"gsi_set_evt_ring_cfg\0".as_ptr()) as *const u8), (2727 as i32));
                    }
                }
            }
        }
        return ((7 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(ctx)).mlock)) as *mut mutex));
    (*(ctx)).props = (*(props));
    if !(scr).is_null() {
        (*(ctx)).scratch = (*(scr));
    }
    mutex_unlock((((&raw mut (*(ctx)).mlock)) as *mut mutex));
    return gsi_reset_evt_ring(evt_ring_hdl);
}

// source line 2741
unsafe extern "C" fn gsi_program_chan_ctx_qos(mut props: *mut gsi_chan_props, mut ee: u32) {
    let mut ch_k_qos: gsihal_reg_gsi_ee_n_gsi_ch_k_qos = core::mem::zeroed::<gsihal_reg_gsi_ee_n_gsi_ch_k_qos>();
    (ch_k_qos).wrr_weight = (((*(props)).low_weight) as u32);
    (ch_k_qos).max_prefetch = (*(props)).max_prefetch;
    (ch_k_qos).use_db_eng = (*(props)).use_db_eng;
    if ((((*(gsi_ctx)).per).ver) >= ((((4 as i32)) as u32))) {
        if ((((*(gsi_ctx)).per).ver) < ((((6 as i32)) as u32))) {
            (ch_k_qos).use_escape_buf_only = (*(props)).prefetch_mode;
        } else {
            (ch_k_qos).prefetch_mode = (*(props)).prefetch_mode;
            (ch_k_qos).empty_lvl_thrshold = (((*(props)).empty_lvl_threshold) as u32);
            if ((((*(gsi_ctx)).per).ver) >= ((((8 as i32)) as u32))) {
                (ch_k_qos).db_in_bytes = (((*(props)).db_in_bytes) as u32);
            }
            if ((((*(gsi_ctx)).per).ver) >= ((((10 as i32)) as u32))) {
                (ch_k_qos).low_latency_en = (((*(props)).low_latency_en) as u32);
            }
        }
    }
    gsihal_write_reg_nk_fields((((51 as i32)) as u32), ee, (((*(props)).ch_id) as u32), (((((&raw mut (ch_k_qos))) as *mut gsihal_reg_gsi_ee_n_gsi_ch_k_qos)) as *const core::ffi::c_void));
}

// source line 2767
unsafe extern "C" fn gsi_program_chan_ctx(mut props: *mut gsi_chan_props, mut ee: u32, mut erindex: u8) {
    let mut ch_k_cntxt_0: gsihal_reg_ch_k_cntxt_0 = core::mem::zeroed::<gsihal_reg_ch_k_cntxt_0>();
    let mut ch_k_cntxt_1: gsihal_reg_ch_k_cntxt_1 = core::mem::zeroed::<gsihal_reg_ch_k_cntxt_1>();
    match (((*(props)).prot) as i128) {
        0 | 1 | 2 | 3 | 4 | 6 | 5 | 7 | 15 => '__kf_sw_1: {
            (ch_k_cntxt_0).chtype_protocol_msb = (0 as u32);
            break '__kf_sw_1;
        },
        8 | 9 | 12 | 11 | 13 => '__kf_sw_1: {
            (ch_k_cntxt_0).chtype_protocol_msb = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d Unsupported protocol %d\n\0".as_ptr()) as *const u8), ((b"gsi_program_chan_ctx\0".as_ptr()) as *const u8), (2793 as i32), (*(props)).prot);
 };
                if !(gsi_ctx).is_null() {
                    {
                        if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d Unsupported protocol %d\n\0".as_ptr()) as *const u8), ((b"gsi_program_chan_ctx\0".as_ptr()) as *const u8), (2793 as i32), (*(props)).prot);
                        }
                    }
                    {
                        if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d Unsupported protocol %d\n\0".as_ptr()) as *const u8), ((b"gsi_program_chan_ctx\0".as_ptr()) as *const u8), (2793 as i32), (*(props)).prot);
                        }
                    }
                }
            }
            { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_gsim_gsi_33();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
            return;
        },
    }
    (ch_k_cntxt_0).chtype_protocol = (*(props)).prot;
    (ch_k_cntxt_0).chtype_dir = (*(props)).dir;
    if ((((*(gsi_ctx)).per).ver) >= ((((10 as i32)) as u32))) {
        (ch_k_cntxt_1).erindex = ((erindex) as u32);
    } else {
        (ch_k_cntxt_0).erindex = ((erindex) as u32);
    }
    (ch_k_cntxt_0).element_size = (*(props)).re_size;
    gsihal_write_reg_nk_fields((((8 as i32)) as u32), ee, (((*(props)).ch_id) as u32), (((((&raw mut (ch_k_cntxt_0))) as *mut gsihal_reg_ch_k_cntxt_0)) as *const core::ffi::c_void));
    (ch_k_cntxt_1).r_length = (*(props)).ring_len;
    gsihal_write_reg_nk_fields((((52 as i32)) as u32), ee, (((*(props)).ch_id) as u32), (((((&raw mut (ch_k_cntxt_1))) as *mut gsihal_reg_ch_k_cntxt_1)) as *const core::ffi::c_void));
    gsihal_write_reg_nk((((53 as i32)) as u32), ee, (((*(props)).ch_id) as u32), (((((*(props)).ring_base_addr) & ((4294967295 as u64)))) as u32));
    gsihal_write_reg_nk((((54 as i32)) as u32), ee, (((*(props)).ch_id) as u32), (((((((*(props)).ring_base_addr) & ((18446744069414584320 as u64)))) >> (((32 as i32)) as u32))) as u32));
    gsi_program_chan_ctx_qos(props, ee);
}

// source line 2821
unsafe extern "C" fn gsi_init_chan_ring(mut props: *mut gsi_chan_props, mut ctx: *mut gsi_ring_ctx) {
    (*(ctx)).base_va = (((*(props)).ring_base_vaddr) as u64);
    (*(ctx)).base = (*(props)).ring_base_addr;
    (*(ctx)).wp = (*(ctx)).base;
    (*(ctx)).rp = (*(ctx)).base;
    (*(ctx)).wp_local = (*(ctx)).base;
    (*(ctx)).rp_local = (*(ctx)).base;
    (*(ctx)).len = (*(props)).ring_len;
    (*(ctx)).elem_sz = (((*(props)).re_size) as u8);
    (*(ctx)).max_num_elem = (((({ let __a: u32 = (*(ctx)).len; let __b: u32 = (((*(ctx)).elem_sz) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_sub((((1 as i32)) as u32)))) as u16);
    (*(ctx)).end = (((*(ctx)).base).wrapping_add((((((((((*(ctx)).max_num_elem) as i32)).wrapping_add((1 as i32)))).wrapping_mul((((*(ctx)).elem_sz) as i32)))) as u64)));
}

// source line 2837
unsafe extern "C" fn gsi_validate_channel_props(mut props: *mut gsi_chan_props) -> i32 {
    let mut ra: u64 = 0 as u64;
    let mut last: u64 = 0 as u64;
    if (((((*(props)).ch_id) as u32)) >= ((*(gsi_ctx)).max_ch)) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d ch_id %u invalid\n\0".as_ptr()) as *const u8), ((b"gsi_validate_channel_props\0".as_ptr()) as *const u8), (2843 as i32), (((*(props)).ch_id) as i32));
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d ch_id %u invalid\n\0".as_ptr()) as *const u8), ((b"gsi_validate_channel_props\0".as_ptr()) as *const u8), (2843 as i32), (((*(props)).ch_id) as i32));
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d ch_id %u invalid\n\0".as_ptr()) as *const u8), ((b"gsi_validate_channel_props\0".as_ptr()) as *const u8), (2843 as i32), (((*(props)).ch_id) as i32));
                    }
                }
            }
        }
        return ((6 as i32)).wrapping_neg();
    }
    if (((((((((((((*(props)).re_size) == ((((4 as i32)) as u32)))) && (({ let __a: u32 = (*(props)).ring_len; let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) != 0))) || ((((((*(props)).re_size) == ((((8 as i32)) as u32)))) && (({ let __a: u32 = (*(props)).ring_len; let __b: u32 = (((8 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) != 0))))) || ((((((*(props)).re_size) == ((((16 as i32)) as u32)))) && (({ let __a: u32 = (*(props)).ring_len; let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) != 0))))) || ((((((*(props)).re_size) == ((((32 as i32)) as u32)))) && (({ let __a: u32 = (*(props)).ring_len; let __b: u32 = (((32 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) != 0))))) || ((((((*(props)).re_size) == ((((64 as i32)) as u32)))) && (({ let __a: u32 = (*(props)).ring_len; let __b: u32 = (((64 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) != 0)))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d bad params ring_len %u not a multiple of re size %u\n\0".as_ptr()) as *const u8), ((b"gsi_validate_channel_props\0".as_ptr()) as *const u8), (2858 as i32), (*(props)).ring_len, (*(props)).re_size);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d bad params ring_len %u not a multiple of re size %u\n\0".as_ptr()) as *const u8), ((b"gsi_validate_channel_props\0".as_ptr()) as *const u8), (2858 as i32), (*(props)).ring_len, (*(props)).re_size);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d bad params ring_len %u not a multiple of re size %u\n\0".as_ptr()) as *const u8), ((b"gsi_validate_channel_props\0".as_ptr()) as *const u8), (2858 as i32), (*(props)).ring_len, (*(props)).re_size);
                    }
                }
            }
        }
        return ((6 as i32)).wrapping_neg();
    }
    if (!(gsihal_check_ring_length_valid((*(props)).ring_len, (*(props)).re_size))) {
        return ((6 as i32)).wrapping_neg();
    }
    ra = (*(props)).ring_base_addr;
    { let mut __base: u32 = ((__roundup_pow_of_two((((*(props)).ring_len) as u64))) as u32);
let mut __rem: u32 = (({ let __a: u64 = ra; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
ra = { let __a: u64 = ra; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem };
    if (((*(props)).ring_base_addr) != (((ra).wrapping_mul(__roundup_pow_of_two((((*(props)).ring_len) as u64)))))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d bad params ring base not aligned 0x%llx align 0x%lx\n\0".as_ptr()) as *const u8), ((b"gsi_validate_channel_props\0".as_ptr()) as *const u8), (2871 as i32), (*(props)).ring_base_addr, __roundup_pow_of_two((((*(props)).ring_len) as u64)));
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d bad params ring base not aligned 0x%llx align 0x%lx\n\0".as_ptr()) as *const u8), ((b"gsi_validate_channel_props\0".as_ptr()) as *const u8), (2871 as i32), (*(props)).ring_base_addr, __roundup_pow_of_two((((*(props)).ring_len) as u64)));
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d bad params ring base not aligned 0x%llx align 0x%lx\n\0".as_ptr()) as *const u8), ((b"gsi_validate_channel_props\0".as_ptr()) as *const u8), (2871 as i32), (*(props)).ring_base_addr, __roundup_pow_of_two((((*(props)).ring_len) as u64)));
                    }
                }
            }
        }
        return ((6 as i32)).wrapping_neg();
    }
    last = (((((*(props)).ring_base_addr).wrapping_add((((*(props)).ring_len) as u64)))).wrapping_sub((((*(props)).re_size) as u64)));
    if (((((*(props)).ring_base_addr) & ((18446744069414584320 as u64)))) != (((last) & ((18446744069414584320 as u64))))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d MSB is not fixed on ring base 0x%llx size 0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_validate_channel_props\0".as_ptr()) as *const u8), (2882 as i32), (*(props)).ring_base_addr, (*(props)).ring_len);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d MSB is not fixed on ring base 0x%llx size 0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_validate_channel_props\0".as_ptr()) as *const u8), (2882 as i32), (*(props)).ring_base_addr, (*(props)).ring_len);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d MSB is not fixed on ring base 0x%llx size 0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_validate_channel_props\0".as_ptr()) as *const u8), (2882 as i32), (*(props)).ring_base_addr, (*(props)).ring_len);
                    }
                }
            }
        }
        return ((6 as i32)).wrapping_neg();
    }
    if (((((*(props)).prot) == ((((2 as i32)) as u32)))) && ((!(!((*(props)).ring_base_vaddr).is_null())))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d protocol %u requires ring base VA\n\0".as_ptr()) as *const u8), ((b"gsi_validate_channel_props\0".as_ptr()) as *const u8), (2888 as i32), (*(props)).prot);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d protocol %u requires ring base VA\n\0".as_ptr()) as *const u8), ((b"gsi_validate_channel_props\0".as_ptr()) as *const u8), (2888 as i32), (*(props)).prot);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d protocol %u requires ring base VA\n\0".as_ptr()) as *const u8), ((b"gsi_validate_channel_props\0".as_ptr()) as *const u8), (2888 as i32), (*(props)).prot);
                    }
                }
            }
        }
        return ((6 as i32)).wrapping_neg();
    }
    if (((((*(props)).low_weight) as i32)) > ((15 as i32))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d invalid channel low weight %u\n\0".as_ptr()) as *const u8), ((b"gsi_validate_channel_props\0".as_ptr()) as *const u8), (2893 as i32), (((*(props)).low_weight) as i32));
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d invalid channel low weight %u\n\0".as_ptr()) as *const u8), ((b"gsi_validate_channel_props\0".as_ptr()) as *const u8), (2893 as i32), (((*(props)).low_weight) as i32));
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d invalid channel low weight %u\n\0".as_ptr()) as *const u8), ((b"gsi_validate_channel_props\0".as_ptr()) as *const u8), (2893 as i32), (((*(props)).low_weight) as i32));
                    }
                }
            }
        }
        return ((6 as i32)).wrapping_neg();
    }
    if (((((*(props)).prot) == ((((2 as i32)) as u32)))) && ((!(((*(props)).xfer_cb).is_some())))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d xfer callback must be provided\n\0".as_ptr()) as *const u8), ((b"gsi_validate_channel_props\0".as_ptr()) as *const u8), (2898 as i32));
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d xfer callback must be provided\n\0".as_ptr()) as *const u8), ((b"gsi_validate_channel_props\0".as_ptr()) as *const u8), (2898 as i32));
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d xfer callback must be provided\n\0".as_ptr()) as *const u8), ((b"gsi_validate_channel_props\0".as_ptr()) as *const u8), (2898 as i32));
                    }
                }
            }
        }
        return ((6 as i32)).wrapping_neg();
    }
    if (!(((*(props)).err_cb).is_some())) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d err callback must be provided\n\0".as_ptr()) as *const u8), ((b"gsi_validate_channel_props\0".as_ptr()) as *const u8), (2903 as i32));
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d err callback must be provided\n\0".as_ptr()) as *const u8), ((b"gsi_validate_channel_props\0".as_ptr()) as *const u8), (2903 as i32));
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d err callback must be provided\n\0".as_ptr()) as *const u8), ((b"gsi_validate_channel_props\0".as_ptr()) as *const u8), (2903 as i32));
                    }
                }
            }
        }
        return ((6 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 2910
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsi_alloc_channel(mut props: *mut gsi_chan_props, mut dev_hdl: u64, mut chan_hdl: *mut u64) -> i32 {
    let mut ctx: *mut gsi_chan_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gsi_chan_ctx);
    let mut res: i32 = 0 as i32;
    let mut ee: i32 = 0 as i32;
    let mut op: u32 = (0 as u32);
    let mut erindex: u8 = 0 as u8;
    let mut user_data: *mut gsi_user_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gsi_user_data);
    let mut user_data_size: u64 = 0 as u64;
    if (!(!(gsi_ctx).is_null())) {
        { {
}
_printk(((b"\x013%s:%d gsi context not allocated\n\0".as_ptr()) as *const u8), ((b"gsi_alloc_channel\0".as_ptr()) as *const u8), (2922 as i32)) };
        return ((8 as i32)).wrapping_neg();
    }
    if (((((!(!(props).is_null()))) || ((!(!(chan_hdl).is_null()))))) || (((dev_hdl) != (((gsi_ctx) as u64))))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d bad params props=%pK dev_hdl=0x%lx chan_hdl=%pK\n\0".as_ptr()) as *const u8), ((b"gsi_alloc_channel\0".as_ptr()) as *const u8), (2928 as i32), props, dev_hdl, chan_hdl);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d bad params props=%pK dev_hdl=0x%lx chan_hdl=%pK\n\0".as_ptr()) as *const u8), ((b"gsi_alloc_channel\0".as_ptr()) as *const u8), (2928 as i32), props, dev_hdl, chan_hdl);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d bad params props=%pK dev_hdl=0x%lx chan_hdl=%pK\n\0".as_ptr()) as *const u8), ((b"gsi_alloc_channel\0".as_ptr()) as *const u8), (2928 as i32), props, dev_hdl, chan_hdl);
                    }
                }
            }
        }
        return ((6 as i32)).wrapping_neg();
    }
    if (gsi_validate_channel_props(props)) != 0 {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d bad params\n\0".as_ptr()) as *const u8), ((b"gsi_alloc_channel\0".as_ptr()) as *const u8), (2933 as i32));
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d bad params\n\0".as_ptr()) as *const u8), ((b"gsi_alloc_channel\0".as_ptr()) as *const u8), (2933 as i32));
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d bad params\n\0".as_ptr()) as *const u8), ((b"gsi_alloc_channel\0".as_ptr()) as *const u8), (2933 as i32));
                    }
                }
            }
        }
        return ((6 as i32)).wrapping_neg();
    }
    if (((*(props)).evt_ring_hdl) != ((((!((0 as i32)))) as u64))) {
        if (((*(props)).evt_ring_hdl) >= ((((*(gsi_ctx)).max_ev) as u64))) {
            {
                { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d invalid evt ring=%lu\n\0".as_ptr()) as *const u8), ((b"gsi_alloc_channel\0".as_ptr()) as *const u8), (2939 as i32), (*(props)).evt_ring_hdl);
 };
                if !(gsi_ctx).is_null() {
                    {
                        if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d invalid evt ring=%lu\n\0".as_ptr()) as *const u8), ((b"gsi_alloc_channel\0".as_ptr()) as *const u8), (2939 as i32), (*(props)).evt_ring_hdl);
                        }
                    }
                    {
                        if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d invalid evt ring=%lu\n\0".as_ptr()) as *const u8), ((b"gsi_alloc_channel\0".as_ptr()) as *const u8), (2939 as i32), (*(props)).evt_ring_hdl);
                        }
                    }
                }
            }
            return ((6 as i32)).wrapping_neg();
        }
        if (((((atomic_read((((((&raw mut ((*((((&raw mut (*(gsi_ctx)).evtr)) as *mut gsi_evt_ctx)).wrapping_offset(((*(props)).evt_ring_hdl) as isize))).chan_ref_cnt)) as *mut atomic_t)) as *const atomic_t))) != 0) && (((((((*((((&raw mut (*(gsi_ctx)).evtr)) as *mut gsi_evt_ctx)).wrapping_offset(((*(props)).evt_ring_hdl) as isize))).props).exclusive) as i32)) != 0))) && (((((*((*((((&raw mut ((*((((&raw mut (*(gsi_ctx)).evtr)) as *mut gsi_evt_ctx)).wrapping_offset(((*(props)).evt_ring_hdl) as isize))).chan)) as *mut *mut gsi_chan_ctx)).wrapping_offset(((0 as i32)) as isize)))).props).prot) != ((((5 as i32)) as u32))))) {
            {
                { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d evt ring=%lu exclusively used by ch_hdl=%pK\n\0".as_ptr()) as *const u8), ((b"gsi_alloc_channel\0".as_ptr()) as *const u8), (2949 as i32), (*(props)).evt_ring_hdl, chan_hdl);
 };
                if !(gsi_ctx).is_null() {
                    {
                        if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d evt ring=%lu exclusively used by ch_hdl=%pK\n\0".as_ptr()) as *const u8), ((b"gsi_alloc_channel\0".as_ptr()) as *const u8), (2949 as i32), (*(props)).evt_ring_hdl, chan_hdl);
                        }
                    }
                    {
                        if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d evt ring=%lu exclusively used by ch_hdl=%pK\n\0".as_ptr()) as *const u8), ((b"gsi_alloc_channel\0".as_ptr()) as *const u8), (2949 as i32), (*(props)).evt_ring_hdl, chan_hdl);
                        }
                    }
                }
            }
            return ((7 as i32)).wrapping_neg();
        }
    }
    ctx = (((((((&raw mut (*(gsi_ctx)).chan)) as *mut gsi_chan_ctx)).wrapping_offset(((*(props)).ch_id) as isize))) as *mut gsi_chan_ctx);
    if (*(ctx)).allocated {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d chan %d already allocated\n\0".as_ptr()) as *const u8), ((b"gsi_alloc_channel\0".as_ptr()) as *const u8), (2956 as i32), (((*(props)).ch_id) as i32));
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d chan %d already allocated\n\0".as_ptr()) as *const u8), ((b"gsi_alloc_channel\0".as_ptr()) as *const u8), (2956 as i32), (((*(props)).ch_id) as i32));
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d chan %d already allocated\n\0".as_ptr()) as *const u8), ((b"gsi_alloc_channel\0".as_ptr()) as *const u8), (2956 as i32), (((*(props)).ch_id) as i32));
                    }
                }
            }
        }
        return ((8 as i32)).wrapping_neg();
    }
    memset(((ctx) as *mut core::ffi::c_void), (0 as i32), (424u64));
    if (((((((*(props)).prot) != ((((4 as i32)) as u32)))) && ((((*(props)).prot) != ((((6 as i32)) as u32)))))) && ((((*(props)).prot) != ((((15 as i32)) as u32))))) {
        user_data_size = (({ let __a: u32 = (*(props)).ring_len; let __b: u32 = (*(props)).re_size; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u64);
    } else {
        user_data_size = (((*(props)).re_size) as u64);
    }
    if (((*(props)).prot) == ((((5 as i32)) as u32))) {
        { let __old = user_data_size; let __nv = __old.wrapping_add((((17 as i32)) as u64)); user_data_size = __nv; __nv };
    }
    user_data = ((devm_kzalloc((*(gsi_ctx)).dev, ((user_data_size).wrapping_mul((16u64))), (3264 as u32))) as *mut gsi_user_data);
    if ((user_data) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut gsi_user_data))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d context not allocated\n\0".as_ptr()) as *const u8), ((b"gsi_alloc_channel\0".as_ptr()) as *const u8), (2980 as i32));
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d context not allocated\n\0".as_ptr()) as *const u8), ((b"gsi_alloc_channel\0".as_ptr()) as *const u8), (2980 as i32));
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d context not allocated\n\0".as_ptr()) as *const u8), ((b"gsi_alloc_channel\0".as_ptr()) as *const u8), (2980 as i32));
                    }
                }
            }
        }
        return ((4 as i32)).wrapping_neg();
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (*(ctx)).mlock)) as *mut mutex), ((b"&ctx->mlock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    init_completion((((&raw mut (*(ctx)).compl)) as *mut completion));
    atomic_set((((&raw mut (*(ctx)).poll_mode)) as *mut atomic_t), (0 as i32));
    (*(ctx)).props = (*(props));
    if ((((*(gsi_ctx)).per).ver) != ((((5 as i32)) as u32))) {
        let mut ch_cmd: gsihal_reg_ee_n_gsi_ch_cmd = core::mem::zeroed::<gsihal_reg_ee_n_gsi_ch_cmd>();
        mutex_lock((((&raw mut (*(gsi_ctx)).mlock)) as *mut mutex));
        ee = ((((*(gsi_ctx)).per).ee) as i32);
        { let __lp = ((&raw mut ((*((((&raw mut (*(gsi_ctx)).ch_dbg)) as *mut ch_debug_stats)).wrapping_offset(((*(props)).ch_id) as isize))).ch_allocate)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        (ch_cmd).chid = (((*(props)).ch_id) as u32);
        (ch_cmd).opcode = op;
        gsihal_write_reg_n_fields((((55 as i32)) as u32), ((ee) as u32), (((((&raw mut (ch_cmd))) as *mut gsihal_reg_ee_n_gsi_ch_cmd)) as *const core::ffi::c_void));
        res = ((wait_for_completion_timeout((((&raw mut (*(ctx)).compl)) as *mut completion), (((1500 as i32)) as u64))) as i32);
        if ((res) == ((0 as i32))) {
            {
                { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d chan_hdl=%u timed out\n\0".as_ptr()) as *const u8), ((b"gsi_alloc_channel\0".as_ptr()) as *const u8), (3000 as i32), (((*(props)).ch_id) as i32));
 };
                if !(gsi_ctx).is_null() {
                    {
                        if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d chan_hdl=%u timed out\n\0".as_ptr()) as *const u8), ((b"gsi_alloc_channel\0".as_ptr()) as *const u8), (3000 as i32), (((*(props)).ch_id) as i32));
                        }
                    }
                    {
                        if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d chan_hdl=%u timed out\n\0".as_ptr()) as *const u8), ((b"gsi_alloc_channel\0".as_ptr()) as *const u8), (3000 as i32), (((*(props)).ch_id) as i32));
                        }
                    }
                }
            }
            mutex_unlock((((&raw mut (*(gsi_ctx)).mlock)) as *mut mutex));
            devm_kfree((*(gsi_ctx)).dev, ((user_data) as *const core::ffi::c_void));
            return ((11 as i32)).wrapping_neg();
        }
        if (((*(ctx)).state) != ((((1 as i32)) as u32))) {
            {
                { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d chan_hdl=%u allocation failed state=%d\n\0".as_ptr()) as *const u8), ((b"gsi_alloc_channel\0".as_ptr()) as *const u8), (3007 as i32), (((*(props)).ch_id) as i32), (*(ctx)).state);
 };
                if !(gsi_ctx).is_null() {
                    {
                        if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d chan_hdl=%u allocation failed state=%d\n\0".as_ptr()) as *const u8), ((b"gsi_alloc_channel\0".as_ptr()) as *const u8), (3007 as i32), (((*(props)).ch_id) as i32), (*(ctx)).state);
                        }
                    }
                    {
                        if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d chan_hdl=%u allocation failed state=%d\n\0".as_ptr()) as *const u8), ((b"gsi_alloc_channel\0".as_ptr()) as *const u8), (3007 as i32), (((*(props)).ch_id) as i32), (*(ctx)).state);
                        }
                    }
                }
            }
            mutex_unlock((((&raw mut (*(gsi_ctx)).mlock)) as *mut mutex));
            devm_kfree((*(gsi_ctx)).dev, ((user_data) as *const core::ffi::c_void));
            return ((4 as i32)).wrapping_neg();
        }
        mutex_unlock((((&raw mut (*(gsi_ctx)).mlock)) as *mut mutex));
    } else {
        mutex_lock((((&raw mut (*(gsi_ctx)).mlock)) as *mut mutex));
        (*(ctx)).state = (((1 as i32)) as u32);
        mutex_unlock((((&raw mut (*(gsi_ctx)).mlock)) as *mut mutex));
    }
    erindex = (((if (((*(props)).evt_ring_hdl) != ((((!((0 as i32)))) as u64))) { (*(props)).evt_ring_hdl } else { (((255 as i32)) as u64) })) as u8);
    if ((((((erindex) as i32)) != ((255 as i32)))) && (((((erindex) as i32)) >= ((31 as i32))))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d invalid erindex %u\n\0".as_ptr()) as *const u8), ((b"gsi_alloc_channel\0".as_ptr()) as *const u8), (3021 as i32), ((erindex) as i32));
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d invalid erindex %u\n\0".as_ptr()) as *const u8), ((b"gsi_alloc_channel\0".as_ptr()) as *const u8), (3021 as i32), ((erindex) as i32));
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d invalid erindex %u\n\0".as_ptr()) as *const u8), ((b"gsi_alloc_channel\0".as_ptr()) as *const u8), (3021 as i32), ((erindex) as i32));
                    }
                }
            }
        }
        devm_kfree((*(gsi_ctx)).dev, ((user_data) as *const core::ffi::c_void));
        return ((6 as i32)).wrapping_neg();
    }
    if ((((erindex) as i32)) < ((31 as i32))) {
        (*(ctx)).evtr = (((((((&raw mut (*(gsi_ctx)).evtr)) as *mut gsi_evt_ctx)).wrapping_offset((erindex) as isize))) as *mut gsi_evt_ctx);
        if (((((*((*(ctx)).evtr)).num_of_chan_allocated) as i32)) >= ((2 as i32))) {
            {
                { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d too many channels sharing the same event ring %u\n\0".as_ptr()) as *const u8), ((b"gsi_alloc_channel\0".as_ptr()) as *const u8), (3032 as i32), ((erindex) as i32));
 };
                if !(gsi_ctx).is_null() {
                    {
                        if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d too many channels sharing the same event ring %u\n\0".as_ptr()) as *const u8), ((b"gsi_alloc_channel\0".as_ptr()) as *const u8), (3032 as i32), ((erindex) as i32));
                        }
                    }
                    {
                        if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d too many channels sharing the same event ring %u\n\0".as_ptr()) as *const u8), ((b"gsi_alloc_channel\0".as_ptr()) as *const u8), (3032 as i32), ((erindex) as i32));
                        }
                    }
                }
            }
            {
                __kabi_asm_gsim_gsi_34();
                {
                    {
                    }
                    core::hint::unreachable_unchecked();
                }
            }
        }
        if (((*(props)).prot) != ((((5 as i32)) as u32))) {
            atomic_inc((((&raw mut (*((*(ctx)).evtr)).chan_ref_cnt)) as *mut atomic_t));
            if ((*((*(ctx)).evtr)).props).exclusive {
                if ((atomic_read((((((&raw mut (*((*(ctx)).evtr)).chan_ref_cnt)) as *mut atomic_t)) as *const atomic_t))) == ((1 as i32))) {
                    (*((((&raw mut (*((*(ctx)).evtr)).chan)) as *mut *mut gsi_chan_ctx)).wrapping_offset(({ let __lp = ((&raw mut (*((*(ctx)).evtr)).num_of_chan_allocated)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = ctx;
                }
            } else {
                (*((((&raw mut (*((*(ctx)).evtr)).chan)) as *mut *mut gsi_chan_ctx)).wrapping_offset(({ let __lp = ((&raw mut (*((*(ctx)).evtr)).num_of_chan_allocated)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = ctx;
            }
        }
    }
    gsi_program_chan_ctx(props, ((*(gsi_ctx)).per).ee, erindex);
    {
        spinlock_check((((&raw mut ((*(ctx)).ring).slock)) as *mut spinlock));
        (*((((&raw mut ((*(ctx)).ring).slock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
    }
    gsi_init_chan_ring(props, (((&raw mut (*(ctx)).ring)) as *mut gsi_ring_ctx));
    if (!(((*(props)).max_re_expected) != 0)) {
        ((*(ctx)).props).max_re_expected = ((*(ctx)).ring).max_num_elem;
    }
    (*(ctx)).user_data = user_data;
    (*(chan_hdl)) = (((*(props)).ch_id) as u64);
    (*(ctx)).allocated = ((1 as i32)) != 0;
    (((*(ctx)).stats).dp).last_timestamp = ((jiffies_to_msecs(core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64))) as u64);
    atomic_inc((((&raw mut (*(gsi_ctx)).num_chan)) as *mut atomic_t));
    if (((*(props)).prot) == ((((5 as i32)) as u32))) {
        ((*(gsi_ctx)).coal_info).ch_id = (*(props)).ch_id;
        ((*(gsi_ctx)).coal_info).evchid = (((*(props)).evt_ring_hdl) as u8);
    }
    return (0 as i32);
}

// source line 3070
unsafe extern "C" fn gsi_alloc_ap_channel(mut chan_hdl: u32) -> i32 {
    let mut ctx: *mut gsi_chan_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gsi_chan_ctx);
    let mut ch_cmd: gsihal_reg_ee_n_gsi_ch_cmd = core::mem::zeroed::<gsihal_reg_ee_n_gsi_ch_cmd>();
    let mut res: i32 = 0 as i32;
    let mut ee: i32 = 0 as i32;
    let mut op: u32 = (0 as u32);
    if (!(!(gsi_ctx).is_null())) {
        { {
}
_printk(((b"\x013%s:%d gsi context not allocated\n\0".as_ptr()) as *const u8), ((b"gsi_alloc_ap_channel\0".as_ptr()) as *const u8), (3079 as i32)) };
        return ((8 as i32)).wrapping_neg();
    }
    ctx = (((((((&raw mut (*(gsi_ctx)).chan)) as *mut gsi_chan_ctx)).wrapping_offset((chan_hdl) as isize))) as *mut gsi_chan_ctx);
    if (*(ctx)).allocated {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d chan %d already allocated\n\0".as_ptr()) as *const u8), ((b"gsi_alloc_ap_channel\0".as_ptr()) as *const u8), (3085 as i32), chan_hdl);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d chan %d already allocated\n\0".as_ptr()) as *const u8), ((b"gsi_alloc_ap_channel\0".as_ptr()) as *const u8), (3085 as i32), chan_hdl);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d chan %d already allocated\n\0".as_ptr()) as *const u8), ((b"gsi_alloc_ap_channel\0".as_ptr()) as *const u8), (3085 as i32), chan_hdl);
                    }
                }
            }
        }
        return ((8 as i32)).wrapping_neg();
    }
    memset(((ctx) as *mut core::ffi::c_void), (0 as i32), (424u64));
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (*(ctx)).mlock)) as *mut mutex), ((b"&ctx->mlock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    init_completion((((&raw mut (*(ctx)).compl)) as *mut completion));
    atomic_set((((&raw mut (*(ctx)).poll_mode)) as *mut atomic_t), (0 as i32));
    mutex_lock((((&raw mut (*(gsi_ctx)).mlock)) as *mut mutex));
    ee = ((((*(gsi_ctx)).per).ee) as i32);
    { let __lp = ((&raw mut ((*((((&raw mut (*(gsi_ctx)).ch_dbg)) as *mut ch_debug_stats)).wrapping_offset((chan_hdl) as isize))).ch_allocate)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    (ch_cmd).chid = chan_hdl;
    (ch_cmd).opcode = op;
    gsihal_write_reg_n_fields((((55 as i32)) as u32), ((ee) as u32), (((((&raw mut (ch_cmd))) as *mut gsihal_reg_ee_n_gsi_ch_cmd)) as *const core::ffi::c_void));
    res = ((wait_for_completion_timeout((((&raw mut (*(ctx)).compl)) as *mut completion), (((1500 as i32)) as u64))) as i32);
    if ((res) == ((0 as i32))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d chan_hdl=%u timed out\n\0".as_ptr()) as *const u8), ((b"gsi_alloc_ap_channel\0".as_ptr()) as *const u8), (3103 as i32), chan_hdl);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d chan_hdl=%u timed out\n\0".as_ptr()) as *const u8), ((b"gsi_alloc_ap_channel\0".as_ptr()) as *const u8), (3103 as i32), chan_hdl);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d chan_hdl=%u timed out\n\0".as_ptr()) as *const u8), ((b"gsi_alloc_ap_channel\0".as_ptr()) as *const u8), (3103 as i32), chan_hdl);
                    }
                }
            }
        }
        mutex_unlock((((&raw mut (*(gsi_ctx)).mlock)) as *mut mutex));
        return ((11 as i32)).wrapping_neg();
    }
    if (((*(ctx)).state) != ((((1 as i32)) as u32))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d chan_hdl=%u allocation failed state=%d\n\0".as_ptr()) as *const u8), ((b"gsi_alloc_ap_channel\0".as_ptr()) as *const u8), (3109 as i32), chan_hdl, (*(ctx)).state);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d chan_hdl=%u allocation failed state=%d\n\0".as_ptr()) as *const u8), ((b"gsi_alloc_ap_channel\0".as_ptr()) as *const u8), (3109 as i32), chan_hdl, (*(ctx)).state);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d chan_hdl=%u allocation failed state=%d\n\0".as_ptr()) as *const u8), ((b"gsi_alloc_ap_channel\0".as_ptr()) as *const u8), (3109 as i32), chan_hdl, (*(ctx)).state);
                    }
                }
            }
        }
        mutex_unlock((((&raw mut (*(gsi_ctx)).mlock)) as *mut mutex));
        return ((4 as i32)).wrapping_neg();
    }
    mutex_unlock((((&raw mut (*(gsi_ctx)).mlock)) as *mut mutex));
    return (0 as i32);
}

// source line 3118
unsafe extern "C" fn __gsi_write_channel_scratch(mut chan_hdl: u64, mut val: gsi_channel_scratch) {
    gsihal_write_reg_nk((((56 as i32)) as u32), ((*(gsi_ctx)).per).ee, ((chan_hdl) as u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (val).data)) as *mut __anon_rec_0dca295237c2)).word1)) as *const u32));
    gsihal_write_reg_nk((((57 as i32)) as u32), ((*(gsi_ctx)).per).ee, ((chan_hdl) as u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (val).data)) as *mut __anon_rec_0dca295237c2)).word2)) as *const u32));
    gsihal_write_reg_nk((((58 as i32)) as u32), ((*(gsi_ctx)).per).ee, ((chan_hdl) as u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (val).data)) as *mut __anon_rec_0dca295237c2)).word3)) as *const u32));
    gsihal_write_reg_nk((((59 as i32)) as u32), ((*(gsi_ctx)).per).ee, ((chan_hdl) as u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (val).data)) as *mut __anon_rec_0dca295237c2)).word4)) as *const u32));
}

// source line 3131
unsafe extern "C" fn __gsi_write_wdi3_channel_scratch2_reg(mut chan_hdl: u64, mut val: gsi_wdi3_channel_scratch2_reg) {
    gsihal_write_reg_nk((((58 as i32)) as u32), ((*(gsi_ctx)).per).ee, ((chan_hdl) as u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (val).data)) as *mut __anon_rec_6478c160841a)).word1)) as *const u32));
}

// source line 3139
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsi_write_channel_scratch3_reg(mut chan_hdl: u64, mut val: gsi_wdi_channel_scratch3_reg) -> i32 {
    let mut ctx: *mut gsi_chan_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gsi_chan_ctx);
    if (!(!(gsi_ctx).is_null())) {
        { {
}
_printk(((b"\x013%s:%d gsi context not allocated\n\0".as_ptr()) as *const u8), ((b"gsi_write_channel_scratch3_reg\0".as_ptr()) as *const u8), (3145 as i32)) };
        return ((8 as i32)).wrapping_neg();
    }
    if ((chan_hdl) >= ((((*(gsi_ctx)).max_ch) as u64))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d bad params chan_hdl=%lu\n\0".as_ptr()) as *const u8), ((b"gsi_write_channel_scratch3_reg\0".as_ptr()) as *const u8), (3150 as i32), chan_hdl);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d bad params chan_hdl=%lu\n\0".as_ptr()) as *const u8), ((b"gsi_write_channel_scratch3_reg\0".as_ptr()) as *const u8), (3150 as i32), chan_hdl);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d bad params chan_hdl=%lu\n\0".as_ptr()) as *const u8), ((b"gsi_write_channel_scratch3_reg\0".as_ptr()) as *const u8), (3150 as i32), chan_hdl);
                    }
                }
            }
        }
        return ((6 as i32)).wrapping_neg();
    }
    ctx = (((((((&raw mut (*(gsi_ctx)).chan)) as *mut gsi_chan_ctx)).wrapping_offset((chan_hdl) as isize))) as *mut gsi_chan_ctx);
    mutex_lock((((&raw mut (*(ctx)).mlock)) as *mut mutex));
    gsi_wdi_channel_scratch::__bf_set_endp_metadatareg_offset((((&raw mut ((*(ctx)).scratch).wdi)) as *mut gsi_wdi_channel_scratch), gsi_wdi_channel_scratch3::__bf_get_endp_metadatareg_offset((((&raw mut (val).wdi)) as *const gsi_wdi_channel_scratch3)));
    gsi_wdi_channel_scratch::__bf_set_qmap_id((((&raw mut ((*(ctx)).scratch).wdi)) as *mut gsi_wdi_channel_scratch), gsi_wdi_channel_scratch3::__bf_get_qmap_id((((&raw mut (val).wdi)) as *const gsi_wdi_channel_scratch3)));
    gsihal_write_reg_nk((((59 as i32)) as u32), ((*(gsi_ctx)).per).ee, ((chan_hdl) as u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (val).data)) as *mut __anon_rec_942bb1ef0f7a)).word1)) as *const u32));
    mutex_unlock((((&raw mut (*(ctx)).mlock)) as *mut mutex));
    return (0 as i32);
}

// source line 3168
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsi_write_channel_scratch2_reg(mut chan_hdl: u64, mut val: gsi_wdi2_channel_scratch2_reg) -> i32 {
    let mut ctx: *mut gsi_chan_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gsi_chan_ctx);
    if (!(!(gsi_ctx).is_null())) {
        { {
}
_printk(((b"\x013%s:%d gsi context not allocated\n\0".as_ptr()) as *const u8), ((b"gsi_write_channel_scratch2_reg\0".as_ptr()) as *const u8), (3174 as i32)) };
        return ((8 as i32)).wrapping_neg();
    }
    if ((chan_hdl) >= ((((*(gsi_ctx)).max_ch) as u64))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d bad params chan_hdl=%lu\n\0".as_ptr()) as *const u8), ((b"gsi_write_channel_scratch2_reg\0".as_ptr()) as *const u8), (3179 as i32), chan_hdl);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d bad params chan_hdl=%lu\n\0".as_ptr()) as *const u8), ((b"gsi_write_channel_scratch2_reg\0".as_ptr()) as *const u8), (3179 as i32), chan_hdl);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d bad params chan_hdl=%lu\n\0".as_ptr()) as *const u8), ((b"gsi_write_channel_scratch2_reg\0".as_ptr()) as *const u8), (3179 as i32), chan_hdl);
                    }
                }
            }
        }
        return ((6 as i32)).wrapping_neg();
    }
    ctx = (((((((&raw mut (*(gsi_ctx)).chan)) as *mut gsi_chan_ctx)).wrapping_offset((chan_hdl) as isize))) as *mut gsi_chan_ctx);
    mutex_lock((((&raw mut (*(ctx)).mlock)) as *mut mutex));
    gsi_wdi2_channel_scratch_new::__bf_set_endp_metadatareg_offset((((&raw mut ((*(ctx)).scratch).wdi2_new)) as *mut gsi_wdi2_channel_scratch_new), gsi_wdi2_channel_scratch2::__bf_get_endp_metadatareg_offset((((&raw mut (val).wdi)) as *const gsi_wdi2_channel_scratch2)));
    gsi_wdi2_channel_scratch_new::__bf_set_qmap_id((((&raw mut ((*(ctx)).scratch).wdi2_new)) as *mut gsi_wdi2_channel_scratch_new), gsi_wdi2_channel_scratch2::__bf_get_qmap_id((((&raw mut (val).wdi)) as *const gsi_wdi2_channel_scratch2)));
    gsi_wdi2_channel_scratch2::__bf_set_update_ri_moderation_threshold((((&raw mut (val).wdi)) as *mut gsi_wdi2_channel_scratch2), gsi_wdi2_channel_scratch_new::__bf_get_update_ri_moderation_threshold((((&raw mut ((*(ctx)).scratch).wdi2_new)) as *const gsi_wdi2_channel_scratch_new)));
    gsihal_write_reg_nk((((58 as i32)) as u32), ((*(gsi_ctx)).per).ee, ((chan_hdl) as u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (val).data)) as *mut __anon_rec_8cf07c1ed0be)).word1)) as *const u32));
    mutex_unlock((((&raw mut (*(ctx)).mlock)) as *mut mutex));
    return (0 as i32);
}

// source line 3205
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsi_status_enabled() -> bool {
    let mut gsi_status: gsihal_reg_gsi_status = core::mem::zeroed::<gsihal_reg_gsi_status>();
    gsihal_read_reg_n_fields((((35 as i32)) as u32), ((*(gsi_ctx)).per).ee, (((((&raw mut (gsi_status))) as *mut gsihal_reg_gsi_status)) as *mut core::ffi::c_void));
    return ((gsi_status).enabled) != 0;
}

// source line 3215
unsafe extern "C" fn __gsi_read_channel_scratch(mut chan_hdl: u64, mut val: *mut gsi_channel_scratch) {
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(val)).data)) as *mut __anon_rec_0dca295237c2)).word1)) as *mut u32, gsihal_read_reg_nk((((56 as i32)) as u32), ((*(gsi_ctx)).per).ee, ((chan_hdl) as u32)));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(val)).data)) as *mut __anon_rec_0dca295237c2)).word2)) as *mut u32, gsihal_read_reg_nk((((57 as i32)) as u32), ((*(gsi_ctx)).per).ee, ((chan_hdl) as u32)));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(val)).data)) as *mut __anon_rec_0dca295237c2)).word3)) as *mut u32, gsihal_read_reg_nk((((58 as i32)) as u32), ((*(gsi_ctx)).per).ee, ((chan_hdl) as u32)));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(val)).data)) as *mut __anon_rec_0dca295237c2)).word4)) as *mut u32, gsihal_read_reg_nk((((59 as i32)) as u32), ((*(gsi_ctx)).per).ee, ((chan_hdl) as u32)));
}

// source line 3228
unsafe extern "C" fn __gsi_read_wdi3_channel_scratch2_reg(mut chan_hdl: u64, mut val: *mut gsi_wdi3_channel_scratch2_reg) {
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(val)).data)) as *mut __anon_rec_6478c160841a)).word1)) as *mut u32, gsihal_read_reg_nk((((58 as i32)) as u32), ((*(gsi_ctx)).per).ee, ((chan_hdl) as u32)));
}

// source line 3236
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsi_write_channel_scratch(mut chan_hdl: u64, mut val: gsi_channel_scratch) -> i32 {
    let mut ctx: *mut gsi_chan_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gsi_chan_ctx);
    if (!(!(gsi_ctx).is_null())) {
        { {
}
_printk(((b"\x013%s:%d gsi context not allocated\n\0".as_ptr()) as *const u8), ((b"gsi_write_channel_scratch\0".as_ptr()) as *const u8), (3242 as i32)) };
        return ((8 as i32)).wrapping_neg();
    }
    if ((chan_hdl) >= ((((*(gsi_ctx)).max_ch) as u64))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d bad params chan_hdl=%lu\n\0".as_ptr()) as *const u8), ((b"gsi_write_channel_scratch\0".as_ptr()) as *const u8), (3247 as i32), chan_hdl);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d bad params chan_hdl=%lu\n\0".as_ptr()) as *const u8), ((b"gsi_write_channel_scratch\0".as_ptr()) as *const u8), (3247 as i32), chan_hdl);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d bad params chan_hdl=%lu\n\0".as_ptr()) as *const u8), ((b"gsi_write_channel_scratch\0".as_ptr()) as *const u8), (3247 as i32), chan_hdl);
                    }
                }
            }
        }
        return ((6 as i32)).wrapping_neg();
    }
    if ((((((*((((&raw mut (*(gsi_ctx)).chan)) as *mut gsi_chan_ctx)).wrapping_offset((chan_hdl) as isize))).state) != ((((1 as i32)) as u32)))) && (((((*((((&raw mut (*(gsi_ctx)).chan)) as *mut gsi_chan_ctx)).wrapping_offset((chan_hdl) as isize))).state) != ((((3 as i32)) as u32))))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d bad state %d\n\0".as_ptr()) as *const u8), ((b"gsi_write_channel_scratch\0".as_ptr()) as *const u8), (3254 as i32), ((*((((&raw mut (*(gsi_ctx)).chan)) as *mut gsi_chan_ctx)).wrapping_offset((chan_hdl) as isize))).state);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d bad state %d\n\0".as_ptr()) as *const u8), ((b"gsi_write_channel_scratch\0".as_ptr()) as *const u8), (3254 as i32), ((*((((&raw mut (*(gsi_ctx)).chan)) as *mut gsi_chan_ctx)).wrapping_offset((chan_hdl) as isize))).state);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d bad state %d\n\0".as_ptr()) as *const u8), ((b"gsi_write_channel_scratch\0".as_ptr()) as *const u8), (3254 as i32), ((*((((&raw mut (*(gsi_ctx)).chan)) as *mut gsi_chan_ctx)).wrapping_offset((chan_hdl) as isize))).state);
                    }
                }
            }
        }
        return ((7 as i32)).wrapping_neg();
    }
    ctx = (((((((&raw mut (*(gsi_ctx)).chan)) as *mut gsi_chan_ctx)).wrapping_offset((chan_hdl) as isize))) as *mut gsi_chan_ctx);
    mutex_lock((((&raw mut (*(ctx)).mlock)) as *mut mutex));
    (*(ctx)).scratch = val;
    __gsi_write_channel_scratch(chan_hdl, val);
    mutex_unlock((((&raw mut (*(ctx)).mlock)) as *mut mutex));
    return (0 as i32);
}

// source line 3269
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsi_write_wdi3_channel_scratch2_reg(mut chan_hdl: u64, mut val: gsi_wdi3_channel_scratch2_reg) -> i32 {
    let mut ctx: *mut gsi_chan_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gsi_chan_ctx);
    if (!(!(gsi_ctx).is_null())) {
        { {
}
_printk(((b"\x013%s:%d gsi context not allocated\n\0".as_ptr()) as *const u8), ((b"gsi_write_wdi3_channel_scratch2_reg\0".as_ptr()) as *const u8), (3275 as i32)) };
        return ((8 as i32)).wrapping_neg();
    }
    if ((chan_hdl) >= ((((*(gsi_ctx)).max_ch) as u64))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d bad params chan_hdl=%lu\n\0".as_ptr()) as *const u8), ((b"gsi_write_wdi3_channel_scratch2_reg\0".as_ptr()) as *const u8), (3280 as i32), chan_hdl);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d bad params chan_hdl=%lu\n\0".as_ptr()) as *const u8), ((b"gsi_write_wdi3_channel_scratch2_reg\0".as_ptr()) as *const u8), (3280 as i32), chan_hdl);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d bad params chan_hdl=%lu\n\0".as_ptr()) as *const u8), ((b"gsi_write_wdi3_channel_scratch2_reg\0".as_ptr()) as *const u8), (3280 as i32), chan_hdl);
                    }
                }
            }
        }
        return ((6 as i32)).wrapping_neg();
    }
    if ((((((((*((((&raw mut (*(gsi_ctx)).chan)) as *mut gsi_chan_ctx)).wrapping_offset((chan_hdl) as isize))).state) != ((((1 as i32)) as u32)))) && (((((*((((&raw mut (*(gsi_ctx)).chan)) as *mut gsi_chan_ctx)).wrapping_offset((chan_hdl) as isize))).state) != ((((2 as i32)) as u32)))))) && (((((*((((&raw mut (*(gsi_ctx)).chan)) as *mut gsi_chan_ctx)).wrapping_offset((chan_hdl) as isize))).state) != ((((3 as i32)) as u32))))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d bad state %d\n\0".as_ptr()) as *const u8), ((b"gsi_write_wdi3_channel_scratch2_reg\0".as_ptr()) as *const u8), (3288 as i32), ((*((((&raw mut (*(gsi_ctx)).chan)) as *mut gsi_chan_ctx)).wrapping_offset((chan_hdl) as isize))).state);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d bad state %d\n\0".as_ptr()) as *const u8), ((b"gsi_write_wdi3_channel_scratch2_reg\0".as_ptr()) as *const u8), (3288 as i32), ((*((((&raw mut (*(gsi_ctx)).chan)) as *mut gsi_chan_ctx)).wrapping_offset((chan_hdl) as isize))).state);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d bad state %d\n\0".as_ptr()) as *const u8), ((b"gsi_write_wdi3_channel_scratch2_reg\0".as_ptr()) as *const u8), (3288 as i32), ((*((((&raw mut (*(gsi_ctx)).chan)) as *mut gsi_chan_ctx)).wrapping_offset((chan_hdl) as isize))).state);
                    }
                }
            }
        }
        return ((7 as i32)).wrapping_neg();
    }
    ctx = (((((((&raw mut (*(gsi_ctx)).chan)) as *mut gsi_chan_ctx)).wrapping_offset((chan_hdl) as isize))) as *mut gsi_chan_ctx);
    mutex_lock((((&raw mut (*(ctx)).mlock)) as *mut mutex));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut ((*(ctx)).scratch).data)) as *mut __anon_rec_0dca295237c2)).word3)) as *mut u32, core::ptr::read_unaligned(((&raw mut (*(((&raw mut (val).data)) as *mut __anon_rec_6478c160841a)).word1)) as *const u32));
    __gsi_write_wdi3_channel_scratch2_reg(chan_hdl, val);
    mutex_unlock((((&raw mut (*(ctx)).mlock)) as *mut mutex));
    return (0 as i32);
}

// source line 3304
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsi_read_channel_scratch(mut chan_hdl: u64, mut val: *mut gsi_channel_scratch) -> i32 {
    let mut ctx: *mut gsi_chan_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gsi_chan_ctx);
    if (!(!(gsi_ctx).is_null())) {
        { {
}
_printk(((b"\x013%s:%d gsi context not allocated\n\0".as_ptr()) as *const u8), ((b"gsi_read_channel_scratch\0".as_ptr()) as *const u8), (3310 as i32)) };
        return ((8 as i32)).wrapping_neg();
    }
    if ((chan_hdl) >= ((((*(gsi_ctx)).max_ch) as u64))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d bad params chan_hdl=%lu\n\0".as_ptr()) as *const u8), ((b"gsi_read_channel_scratch\0".as_ptr()) as *const u8), (3315 as i32), chan_hdl);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d bad params chan_hdl=%lu\n\0".as_ptr()) as *const u8), ((b"gsi_read_channel_scratch\0".as_ptr()) as *const u8), (3315 as i32), chan_hdl);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d bad params chan_hdl=%lu\n\0".as_ptr()) as *const u8), ((b"gsi_read_channel_scratch\0".as_ptr()) as *const u8), (3315 as i32), chan_hdl);
                    }
                }
            }
        }
        return ((6 as i32)).wrapping_neg();
    }
    if ((((((((*((((&raw mut (*(gsi_ctx)).chan)) as *mut gsi_chan_ctx)).wrapping_offset((chan_hdl) as isize))).state) != ((((1 as i32)) as u32)))) && (((((*((((&raw mut (*(gsi_ctx)).chan)) as *mut gsi_chan_ctx)).wrapping_offset((chan_hdl) as isize))).state) != ((((2 as i32)) as u32)))))) && (((((*((((&raw mut (*(gsi_ctx)).chan)) as *mut gsi_chan_ctx)).wrapping_offset((chan_hdl) as isize))).state) != ((((3 as i32)) as u32))))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d bad state %d\n\0".as_ptr()) as *const u8), ((b"gsi_read_channel_scratch\0".as_ptr()) as *const u8), (3323 as i32), ((*((((&raw mut (*(gsi_ctx)).chan)) as *mut gsi_chan_ctx)).wrapping_offset((chan_hdl) as isize))).state);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d bad state %d\n\0".as_ptr()) as *const u8), ((b"gsi_read_channel_scratch\0".as_ptr()) as *const u8), (3323 as i32), ((*((((&raw mut (*(gsi_ctx)).chan)) as *mut gsi_chan_ctx)).wrapping_offset((chan_hdl) as isize))).state);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d bad state %d\n\0".as_ptr()) as *const u8), ((b"gsi_read_channel_scratch\0".as_ptr()) as *const u8), (3323 as i32), ((*((((&raw mut (*(gsi_ctx)).chan)) as *mut gsi_chan_ctx)).wrapping_offset((chan_hdl) as isize))).state);
                    }
                }
            }
        }
        return ((7 as i32)).wrapping_neg();
    }
    ctx = (((((((&raw mut (*(gsi_ctx)).chan)) as *mut gsi_chan_ctx)).wrapping_offset((chan_hdl) as isize))) as *mut gsi_chan_ctx);
    mutex_lock((((&raw mut (*(ctx)).mlock)) as *mut mutex));
    __gsi_read_channel_scratch(chan_hdl, val);
    mutex_unlock((((&raw mut (*(ctx)).mlock)) as *mut mutex));
    return (0 as i32);
}

// source line 3337
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsi_read_wdi3_channel_scratch2_reg(mut chan_hdl: u64, mut val: *mut gsi_wdi3_channel_scratch2_reg) -> i32 {
    let mut ctx: *mut gsi_chan_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gsi_chan_ctx);
    if (!(!(gsi_ctx).is_null())) {
        { {
}
_printk(((b"\x013%s:%d gsi context not allocated\n\0".as_ptr()) as *const u8), ((b"gsi_read_wdi3_channel_scratch2_reg\0".as_ptr()) as *const u8), (3343 as i32)) };
        return ((8 as i32)).wrapping_neg();
    }
    if ((chan_hdl) >= ((((*(gsi_ctx)).max_ch) as u64))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d bad params chan_hdl=%lu\n\0".as_ptr()) as *const u8), ((b"gsi_read_wdi3_channel_scratch2_reg\0".as_ptr()) as *const u8), (3348 as i32), chan_hdl);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d bad params chan_hdl=%lu\n\0".as_ptr()) as *const u8), ((b"gsi_read_wdi3_channel_scratch2_reg\0".as_ptr()) as *const u8), (3348 as i32), chan_hdl);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d bad params chan_hdl=%lu\n\0".as_ptr()) as *const u8), ((b"gsi_read_wdi3_channel_scratch2_reg\0".as_ptr()) as *const u8), (3348 as i32), chan_hdl);
                    }
                }
            }
        }
        return ((6 as i32)).wrapping_neg();
    }
    if ((((((((*((((&raw mut (*(gsi_ctx)).chan)) as *mut gsi_chan_ctx)).wrapping_offset((chan_hdl) as isize))).state) != ((((1 as i32)) as u32)))) && (((((*((((&raw mut (*(gsi_ctx)).chan)) as *mut gsi_chan_ctx)).wrapping_offset((chan_hdl) as isize))).state) != ((((2 as i32)) as u32)))))) && (((((*((((&raw mut (*(gsi_ctx)).chan)) as *mut gsi_chan_ctx)).wrapping_offset((chan_hdl) as isize))).state) != ((((3 as i32)) as u32))))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d bad state %d\n\0".as_ptr()) as *const u8), ((b"gsi_read_wdi3_channel_scratch2_reg\0".as_ptr()) as *const u8), (3356 as i32), ((*((((&raw mut (*(gsi_ctx)).chan)) as *mut gsi_chan_ctx)).wrapping_offset((chan_hdl) as isize))).state);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d bad state %d\n\0".as_ptr()) as *const u8), ((b"gsi_read_wdi3_channel_scratch2_reg\0".as_ptr()) as *const u8), (3356 as i32), ((*((((&raw mut (*(gsi_ctx)).chan)) as *mut gsi_chan_ctx)).wrapping_offset((chan_hdl) as isize))).state);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d bad state %d\n\0".as_ptr()) as *const u8), ((b"gsi_read_wdi3_channel_scratch2_reg\0".as_ptr()) as *const u8), (3356 as i32), ((*((((&raw mut (*(gsi_ctx)).chan)) as *mut gsi_chan_ctx)).wrapping_offset((chan_hdl) as isize))).state);
                    }
                }
            }
        }
        return ((7 as i32)).wrapping_neg();
    }
    ctx = (((((((&raw mut (*(gsi_ctx)).chan)) as *mut gsi_chan_ctx)).wrapping_offset((chan_hdl) as isize))) as *mut gsi_chan_ctx);
    mutex_lock((((&raw mut (*(ctx)).mlock)) as *mut mutex));
    __gsi_read_wdi3_channel_scratch2_reg(chan_hdl, val);
    mutex_unlock((((&raw mut (*(ctx)).mlock)) as *mut mutex));
    return (0 as i32);
}

// source line 3371
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsi_update_mhi_channel_scratch(mut chan_hdl: u64, mut mscr: gsi_mhi_channel_scratch) -> i32 {
    let mut ctx: *mut gsi_chan_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gsi_chan_ctx);
    if (!(!(gsi_ctx).is_null())) {
        { {
}
_printk(((b"\x013%s:%d gsi context not allocated\n\0".as_ptr()) as *const u8), ((b"gsi_update_mhi_channel_scratch\0".as_ptr()) as *const u8), (3377 as i32)) };
        return ((8 as i32)).wrapping_neg();
    }
    if ((chan_hdl) >= ((((*(gsi_ctx)).max_ch) as u64))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d bad params chan_hdl=%lu\n\0".as_ptr()) as *const u8), ((b"gsi_update_mhi_channel_scratch\0".as_ptr()) as *const u8), (3382 as i32), chan_hdl);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d bad params chan_hdl=%lu\n\0".as_ptr()) as *const u8), ((b"gsi_update_mhi_channel_scratch\0".as_ptr()) as *const u8), (3382 as i32), chan_hdl);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d bad params chan_hdl=%lu\n\0".as_ptr()) as *const u8), ((b"gsi_update_mhi_channel_scratch\0".as_ptr()) as *const u8), (3382 as i32), chan_hdl);
                    }
                }
            }
        }
        return ((6 as i32)).wrapping_neg();
    }
    if ((((((*((((&raw mut (*(gsi_ctx)).chan)) as *mut gsi_chan_ctx)).wrapping_offset((chan_hdl) as isize))).state) != ((((1 as i32)) as u32)))) && (((((*((((&raw mut (*(gsi_ctx)).chan)) as *mut gsi_chan_ctx)).wrapping_offset((chan_hdl) as isize))).state) != ((((3 as i32)) as u32))))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d bad state %d\n\0".as_ptr()) as *const u8), ((b"gsi_update_mhi_channel_scratch\0".as_ptr()) as *const u8), (3389 as i32), ((*((((&raw mut (*(gsi_ctx)).chan)) as *mut gsi_chan_ctx)).wrapping_offset((chan_hdl) as isize))).state);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d bad state %d\n\0".as_ptr()) as *const u8), ((b"gsi_update_mhi_channel_scratch\0".as_ptr()) as *const u8), (3389 as i32), ((*((((&raw mut (*(gsi_ctx)).chan)) as *mut gsi_chan_ctx)).wrapping_offset((chan_hdl) as isize))).state);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d bad state %d\n\0".as_ptr()) as *const u8), ((b"gsi_update_mhi_channel_scratch\0".as_ptr()) as *const u8), (3389 as i32), ((*((((&raw mut (*(gsi_ctx)).chan)) as *mut gsi_chan_ctx)).wrapping_offset((chan_hdl) as isize))).state);
                    }
                }
            }
        }
        return ((7 as i32)).wrapping_neg();
    }
    ctx = (((((((&raw mut (*(gsi_ctx)).chan)) as *mut gsi_chan_ctx)).wrapping_offset((chan_hdl) as isize))) as *mut gsi_chan_ctx);
    mutex_lock((((&raw mut (*(ctx)).mlock)) as *mut mutex));
    (*(ctx)).scratch = __gsi_update_mhi_channel_scratch(chan_hdl, mscr);
    mutex_unlock((((&raw mut (*(ctx)).mlock)) as *mut mutex));
    return (0 as i32);
}

// source line 3403
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsi_query_channel_db_addr(mut chan_hdl: u64, mut db_addr_wp_lsb: *mut u32, mut db_addr_wp_msb: *mut u32) -> i32 {
    if (!(!(gsi_ctx).is_null())) {
        { {
}
_printk(((b"\x013%s:%d gsi context not allocated\n\0".as_ptr()) as *const u8), ((b"gsi_query_channel_db_addr\0".as_ptr()) as *const u8), (3407 as i32)) };
        return ((8 as i32)).wrapping_neg();
    }
    if (((!(!(db_addr_wp_msb).is_null()))) || ((!(!(db_addr_wp_lsb).is_null())))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d bad params msb=%pK lsb=%pK\n\0".as_ptr()) as *const u8), ((b"gsi_query_channel_db_addr\0".as_ptr()) as *const u8), (3413 as i32), db_addr_wp_msb, db_addr_wp_lsb);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d bad params msb=%pK lsb=%pK\n\0".as_ptr()) as *const u8), ((b"gsi_query_channel_db_addr\0".as_ptr()) as *const u8), (3413 as i32), db_addr_wp_msb, db_addr_wp_lsb);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d bad params msb=%pK lsb=%pK\n\0".as_ptr()) as *const u8), ((b"gsi_query_channel_db_addr\0".as_ptr()) as *const u8), (3413 as i32), db_addr_wp_msb, db_addr_wp_lsb);
                    }
                }
            }
        }
        return ((6 as i32)).wrapping_neg();
    }
    if ((chan_hdl) >= ((((*(gsi_ctx)).max_ch) as u64))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d bad params chan_hdl=%lu\n\0".as_ptr()) as *const u8), ((b"gsi_query_channel_db_addr\0".as_ptr()) as *const u8), (3418 as i32), chan_hdl);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d bad params chan_hdl=%lu\n\0".as_ptr()) as *const u8), ((b"gsi_query_channel_db_addr\0".as_ptr()) as *const u8), (3418 as i32), chan_hdl);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d bad params chan_hdl=%lu\n\0".as_ptr()) as *const u8), ((b"gsi_query_channel_db_addr\0".as_ptr()) as *const u8), (3418 as i32), chan_hdl);
                    }
                }
            }
        }
        return ((6 as i32)).wrapping_neg();
    }
    if ((((*((((&raw mut (*(gsi_ctx)).chan)) as *mut gsi_chan_ctx)).wrapping_offset((chan_hdl) as isize))).state) == ((0 as u32))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d bad state %d\n\0".as_ptr()) as *const u8), ((b"gsi_query_channel_db_addr\0".as_ptr()) as *const u8), (3424 as i32), ((*((((&raw mut (*(gsi_ctx)).chan)) as *mut gsi_chan_ctx)).wrapping_offset((chan_hdl) as isize))).state);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d bad state %d\n\0".as_ptr()) as *const u8), ((b"gsi_query_channel_db_addr\0".as_ptr()) as *const u8), (3424 as i32), ((*((((&raw mut (*(gsi_ctx)).chan)) as *mut gsi_chan_ctx)).wrapping_offset((chan_hdl) as isize))).state);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d bad state %d\n\0".as_ptr()) as *const u8), ((b"gsi_query_channel_db_addr\0".as_ptr()) as *const u8), (3424 as i32), ((*((((&raw mut (*(gsi_ctx)).chan)) as *mut gsi_chan_ctx)).wrapping_offset((chan_hdl) as isize))).state);
                    }
                }
            }
        }
        return ((7 as i32)).wrapping_neg();
    }
    (*(db_addr_wp_lsb)) = ((((((*(gsi_ctx)).per).phys_addr).wrapping_add(((gsihal_get_reg_nk_ofst((((18 as i32)) as u32), ((*(gsi_ctx)).per).ee, ((chan_hdl) as u32))) as u64)))) as u32);
    (*(db_addr_wp_msb)) = ((((((*(gsi_ctx)).per).phys_addr).wrapping_add(((gsihal_get_reg_nk_ofst((((50 as i32)) as u32), ((*(gsi_ctx)).per).ee, ((chan_hdl) as u32))) as u64)))) as u32);
    return (0 as i32);
}

// source line 3439
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsi_pending_irq_type() -> i32 {
    let mut ee: i32 = ((((*(gsi_ctx)).per).ee) as i32);
    return ((gsihal_read_reg_n((((6 as i32)) as u32), ((ee) as u32))) as i32);
}

// source line 3447
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsi_start_channel(mut chan_hdl: u64) -> i32 {
    let mut op: u32 = (((1 as i32)) as u32);
    let mut val: u32 = 0 as u32;
    let mut ch_cmd: gsihal_reg_ee_n_gsi_ch_cmd = core::mem::zeroed::<gsihal_reg_ee_n_gsi_ch_cmd>();
    let mut ctx: *mut gsi_chan_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gsi_chan_ctx);
    if (!(!(gsi_ctx).is_null())) {
        { {
}
_printk(((b"\x013%s:%d gsi context not allocated\n\0".as_ptr()) as *const u8), ((b"gsi_start_channel\0".as_ptr()) as *const u8), (3455 as i32)) };
        return ((8 as i32)).wrapping_neg();
    }
    if ((chan_hdl) >= ((((*(gsi_ctx)).max_ch) as u64))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d bad params chan_hdl=%lu\n\0".as_ptr()) as *const u8), ((b"gsi_start_channel\0".as_ptr()) as *const u8), (3460 as i32), chan_hdl);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d bad params chan_hdl=%lu\n\0".as_ptr()) as *const u8), ((b"gsi_start_channel\0".as_ptr()) as *const u8), (3460 as i32), chan_hdl);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d bad params chan_hdl=%lu\n\0".as_ptr()) as *const u8), ((b"gsi_start_channel\0".as_ptr()) as *const u8), (3460 as i32), chan_hdl);
                    }
                }
            }
        }
        return ((6 as i32)).wrapping_neg();
    }
    ctx = (((((((&raw mut (*(gsi_ctx)).chan)) as *mut gsi_chan_ctx)).wrapping_offset((chan_hdl) as isize))) as *mut gsi_chan_ctx);
    if (((*(ctx)).state) == ((((2 as i32)) as u32))) {
        {
            {  };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d chan_hdl=%lu already in started state\n\0".as_ptr()) as *const u8), ((b"gsi_start_channel\0".as_ptr()) as *const u8), (3467 as i32), chan_hdl);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d chan_hdl=%lu already in started state\n\0".as_ptr()) as *const u8), ((b"gsi_start_channel\0".as_ptr()) as *const u8), (3467 as i32), chan_hdl);
                    }
                }
            }
        }
        return (0 as i32);
    }
    if (((((((*(ctx)).state) != ((((1 as i32)) as u32)))) && ((((*(ctx)).state) != ((((4 as i32)) as u32)))))) && ((((*(ctx)).state) != ((((3 as i32)) as u32))))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d bad state %d\n\0".as_ptr()) as *const u8), ((b"gsi_start_channel\0".as_ptr()) as *const u8), (3474 as i32), (*(ctx)).state);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d bad state %d\n\0".as_ptr()) as *const u8), ((b"gsi_start_channel\0".as_ptr()) as *const u8), (3474 as i32), (*(ctx)).state);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d bad state %d\n\0".as_ptr()) as *const u8), ((b"gsi_start_channel\0".as_ptr()) as *const u8), (3474 as i32), (*(ctx)).state);
                    }
                }
            }
        }
        return ((7 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(gsi_ctx)).mlock)) as *mut mutex));
    reinit_completion((((&raw mut (*(ctx)).compl)) as *mut completion));
    val = gsihal_read_reg_n((((32 as i32)) as u32), ((*(gsi_ctx)).per).ee);
    if ((((!((*(ctx)).evtr).is_null()) && (((((*((*(ctx)).evtr)).props).intf) == ((((2 as i32)) as u32)))))) && (((val) != ((((1 as i32)) as u32))))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d GSI_EE_n_CNTXT_INTSET %d\n\0".as_ptr()) as *const u8), ((b"gsi_start_channel\0".as_ptr()) as *const u8), (3486 as i32), val);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d GSI_EE_n_CNTXT_INTSET %d\n\0".as_ptr()) as *const u8), ((b"gsi_start_channel\0".as_ptr()) as *const u8), (3486 as i32), val);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d GSI_EE_n_CNTXT_INTSET %d\n\0".as_ptr()) as *const u8), ((b"gsi_start_channel\0".as_ptr()) as *const u8), (3486 as i32), val);
                    }
                }
            }
        }
        {
            __kabi_asm_gsim_gsi_35();
            {
                {
                }
                core::hint::unreachable_unchecked();
            }
        }
    }
    { let __lp = ((&raw mut ((*((((&raw mut (*(gsi_ctx)).ch_dbg)) as *mut ch_debug_stats)).wrapping_offset((chan_hdl) as isize))).ch_start)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    (ch_cmd).chid = ((chan_hdl) as u32);
    (ch_cmd).opcode = op;
    gsihal_write_reg_n_fields((((55 as i32)) as u32), ((*(gsi_ctx)).per).ee, (((((&raw mut (ch_cmd))) as *mut gsihal_reg_ee_n_gsi_ch_cmd)) as *const core::ffi::c_void));
    {
        {  };
        if !(gsi_ctx).is_null() {
            {
                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d GSI Channel Start, waiting for completion\n\0".as_ptr()) as *const u8), ((b"gsi_start_channel\0".as_ptr()) as *const u8), (3495 as i32));
                }
            }
            {
                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d GSI Channel Start, waiting for completion\n\0".as_ptr()) as *const u8), ((b"gsi_start_channel\0".as_ptr()) as *const u8), (3495 as i32));
                }
            }
        }
    }
    gsi_channel_state_change_wait(chan_hdl, ctx, (((1000 as i32)) as u32), op);
    if (((((*(ctx)).state) != ((((2 as i32)) as u32)))) && ((((*(ctx)).state) != ((((5 as i32)) as u32))))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d chan=%lu timed out, unexpected state=%u\n\0".as_ptr()) as *const u8), ((b"gsi_start_channel\0".as_ptr()) as *const u8), (3507 as i32), chan_hdl, (*(ctx)).state);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d chan=%lu timed out, unexpected state=%u\n\0".as_ptr()) as *const u8), ((b"gsi_start_channel\0".as_ptr()) as *const u8), (3507 as i32), chan_hdl, (*(ctx)).state);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d chan=%lu timed out, unexpected state=%u\n\0".as_ptr()) as *const u8), ((b"gsi_start_channel\0".as_ptr()) as *const u8), (3507 as i32), chan_hdl, (*(ctx)).state);
                    }
                }
            }
        }
        gsi_dump_ch_info(chan_hdl);
        {
            __kabi_asm_gsim_gsi_36();
            {
                {
                }
                core::hint::unreachable_unchecked();
            }
        }
    }
    {
        {  };
        if !(gsi_ctx).is_null() {
            {
                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d GSI Channel=%lu Start success\n\0".as_ptr()) as *const u8), ((b"gsi_start_channel\0".as_ptr()) as *const u8), (3512 as i32), chan_hdl);
                }
            }
            {
                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d GSI Channel=%lu Start success\n\0".as_ptr()) as *const u8), ((b"gsi_start_channel\0".as_ptr()) as *const u8), (3512 as i32), chan_hdl);
                }
            }
        }
    }
    gsihal_write_reg_nk((((50 as i32)) as u32), ((*(gsi_ctx)).per).ee, ((((*(ctx)).props).ch_id) as u32), ((((((((*(ctx)).ring).wp_local) & ((18446744069414584320 as u64)))) >> (((32 as i32)) as u32))) as u32));
    mutex_unlock((((&raw mut (*(gsi_ctx)).mlock)) as *mut mutex));
    return (0 as i32);
}

// source line 3524
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsi_dump_ch_info(mut chan_hdl: u64) {
    let mut val: u32 = 0 as u32;
    if (!(!(gsi_ctx).is_null())) {
        { {
}
_printk(((b"\x013%s:%d gsi context not allocated\n\0".as_ptr()) as *const u8), ((b"gsi_dump_ch_info\0".as_ptr()) as *const u8), (3529 as i32)) };
        return;
    }
    if ((chan_hdl) >= ((((*(gsi_ctx)).max_ch) as u64))) {
        {
            {  };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d invalid chan id %lu\n\0".as_ptr()) as *const u8), ((b"gsi_dump_ch_info\0".as_ptr()) as *const u8), (3534 as i32), chan_hdl);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d invalid chan id %lu\n\0".as_ptr()) as *const u8), ((b"gsi_dump_ch_info\0".as_ptr()) as *const u8), (3534 as i32), chan_hdl);
                    }
                }
            }
        }
        return;
    }
    val = gsihal_read_reg_nk((((8 as i32)) as u32), ((*(gsi_ctx)).per).ee, ((chan_hdl) as u32));
    {
        { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d CH%2lu CTX0  0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_dump_ch_info\0".as_ptr()) as *const u8), (3540 as i32), chan_hdl, val);
 };
        if !(gsi_ctx).is_null() {
            {
                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d CH%2lu CTX0  0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_dump_ch_info\0".as_ptr()) as *const u8), (3540 as i32), chan_hdl, val);
                }
            }
            {
                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d CH%2lu CTX0  0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_dump_ch_info\0".as_ptr()) as *const u8), (3540 as i32), chan_hdl, val);
                }
            }
        }
    }
    val = gsihal_read_reg_nk((((52 as i32)) as u32), ((*(gsi_ctx)).per).ee, ((chan_hdl) as u32));
    {
        { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d CH%2lu CTX1  0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_dump_ch_info\0".as_ptr()) as *const u8), (3543 as i32), chan_hdl, val);
 };
        if !(gsi_ctx).is_null() {
            {
                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d CH%2lu CTX1  0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_dump_ch_info\0".as_ptr()) as *const u8), (3543 as i32), chan_hdl, val);
                }
            }
            {
                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d CH%2lu CTX1  0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_dump_ch_info\0".as_ptr()) as *const u8), (3543 as i32), chan_hdl, val);
                }
            }
        }
    }
    val = gsihal_read_reg_nk((((53 as i32)) as u32), ((*(gsi_ctx)).per).ee, ((chan_hdl) as u32));
    {
        { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d CH%2lu CTX2  0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_dump_ch_info\0".as_ptr()) as *const u8), (3546 as i32), chan_hdl, val);
 };
        if !(gsi_ctx).is_null() {
            {
                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d CH%2lu CTX2  0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_dump_ch_info\0".as_ptr()) as *const u8), (3546 as i32), chan_hdl, val);
                }
            }
            {
                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d CH%2lu CTX2  0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_dump_ch_info\0".as_ptr()) as *const u8), (3546 as i32), chan_hdl, val);
                }
            }
        }
    }
    val = gsihal_read_reg_nk((((54 as i32)) as u32), ((*(gsi_ctx)).per).ee, ((chan_hdl) as u32));
    {
        { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d CH%2lu CTX3  0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_dump_ch_info\0".as_ptr()) as *const u8), (3549 as i32), chan_hdl, val);
 };
        if !(gsi_ctx).is_null() {
            {
                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d CH%2lu CTX3  0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_dump_ch_info\0".as_ptr()) as *const u8), (3549 as i32), chan_hdl, val);
                }
            }
            {
                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d CH%2lu CTX3  0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_dump_ch_info\0".as_ptr()) as *const u8), (3549 as i32), chan_hdl, val);
                }
            }
        }
    }
    val = gsihal_read_reg_nk((((66 as i32)) as u32), ((*(gsi_ctx)).per).ee, ((chan_hdl) as u32));
    {
        { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d CH%2lu CTX4  0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_dump_ch_info\0".as_ptr()) as *const u8), (3552 as i32), chan_hdl, val);
 };
        if !(gsi_ctx).is_null() {
            {
                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d CH%2lu CTX4  0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_dump_ch_info\0".as_ptr()) as *const u8), (3552 as i32), chan_hdl, val);
                }
            }
            {
                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d CH%2lu CTX4  0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_dump_ch_info\0".as_ptr()) as *const u8), (3552 as i32), chan_hdl, val);
                }
            }
        }
    }
    val = gsihal_read_reg_nk((((67 as i32)) as u32), ((*(gsi_ctx)).per).ee, ((chan_hdl) as u32));
    {
        { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d CH%2lu CTX5  0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_dump_ch_info\0".as_ptr()) as *const u8), (3555 as i32), chan_hdl, val);
 };
        if !(gsi_ctx).is_null() {
            {
                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d CH%2lu CTX5  0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_dump_ch_info\0".as_ptr()) as *const u8), (3555 as i32), chan_hdl, val);
                }
            }
            {
                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d CH%2lu CTX5  0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_dump_ch_info\0".as_ptr()) as *const u8), (3555 as i32), chan_hdl, val);
                }
            }
        }
    }
    val = gsihal_read_reg_nk((((68 as i32)) as u32), ((*(gsi_ctx)).per).ee, ((chan_hdl) as u32));
    {
        { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d CH%2lu CTX6  0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_dump_ch_info\0".as_ptr()) as *const u8), (3558 as i32), chan_hdl, val);
 };
        if !(gsi_ctx).is_null() {
            {
                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d CH%2lu CTX6  0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_dump_ch_info\0".as_ptr()) as *const u8), (3558 as i32), chan_hdl, val);
                }
            }
            {
                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d CH%2lu CTX6  0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_dump_ch_info\0".as_ptr()) as *const u8), (3558 as i32), chan_hdl, val);
                }
            }
        }
    }
    val = gsihal_read_reg_nk((((69 as i32)) as u32), ((*(gsi_ctx)).per).ee, ((chan_hdl) as u32));
    {
        { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d CH%2lu CTX7  0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_dump_ch_info\0".as_ptr()) as *const u8), (3561 as i32), chan_hdl, val);
 };
        if !(gsi_ctx).is_null() {
            {
                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d CH%2lu CTX7  0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_dump_ch_info\0".as_ptr()) as *const u8), (3561 as i32), chan_hdl, val);
                }
            }
            {
                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d CH%2lu CTX7  0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_dump_ch_info\0".as_ptr()) as *const u8), (3561 as i32), chan_hdl, val);
                }
            }
        }
    }
    if ((((*(gsi_ctx)).per).ver) >= ((((10 as i32)) as u32))) {
        val = gsihal_read_reg_nk((((70 as i32)) as u32), ((*(gsi_ctx)).per).ee, ((chan_hdl) as u32));
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d CH%2lu CTX8  0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_dump_ch_info\0".as_ptr()) as *const u8), (3565 as i32), chan_hdl, val);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d CH%2lu CTX8  0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_dump_ch_info\0".as_ptr()) as *const u8), (3565 as i32), chan_hdl, val);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d CH%2lu CTX8  0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_dump_ch_info\0".as_ptr()) as *const u8), (3565 as i32), chan_hdl, val);
                    }
                }
            }
        }
    }
    val = gsihal_read_reg_nk((((120 as i32)) as u32), ((*(gsi_ctx)).per).ee, ((chan_hdl) as u32));
    {
        { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d CH%2lu REFRP 0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_dump_ch_info\0".as_ptr()) as *const u8), (3569 as i32), chan_hdl, val);
 };
        if !(gsi_ctx).is_null() {
            {
                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d CH%2lu REFRP 0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_dump_ch_info\0".as_ptr()) as *const u8), (3569 as i32), chan_hdl, val);
                }
            }
            {
                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d CH%2lu REFRP 0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_dump_ch_info\0".as_ptr()) as *const u8), (3569 as i32), chan_hdl, val);
                }
            }
        }
    }
    val = gsihal_read_reg_nk((((121 as i32)) as u32), ((*(gsi_ctx)).per).ee, ((chan_hdl) as u32));
    {
        { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d CH%2lu REFWP 0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_dump_ch_info\0".as_ptr()) as *const u8), (3572 as i32), chan_hdl, val);
 };
        if !(gsi_ctx).is_null() {
            {
                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d CH%2lu REFWP 0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_dump_ch_info\0".as_ptr()) as *const u8), (3572 as i32), chan_hdl, val);
                }
            }
            {
                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d CH%2lu REFWP 0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_dump_ch_info\0".as_ptr()) as *const u8), (3572 as i32), chan_hdl, val);
                }
            }
        }
    }
    val = gsihal_read_reg_nk((((51 as i32)) as u32), ((*(gsi_ctx)).per).ee, ((chan_hdl) as u32));
    {
        { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d CH%2lu QOS   0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_dump_ch_info\0".as_ptr()) as *const u8), (3575 as i32), chan_hdl, val);
 };
        if !(gsi_ctx).is_null() {
            {
                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d CH%2lu QOS   0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_dump_ch_info\0".as_ptr()) as *const u8), (3575 as i32), chan_hdl, val);
                }
            }
            {
                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d CH%2lu QOS   0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_dump_ch_info\0".as_ptr()) as *const u8), (3575 as i32), chan_hdl, val);
                }
            }
        }
    }
    val = gsihal_read_reg_nk((((56 as i32)) as u32), ((*(gsi_ctx)).per).ee, ((chan_hdl) as u32));
    {
        { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d CH%2lu SCR0  0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_dump_ch_info\0".as_ptr()) as *const u8), (3578 as i32), chan_hdl, val);
 };
        if !(gsi_ctx).is_null() {
            {
                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d CH%2lu SCR0  0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_dump_ch_info\0".as_ptr()) as *const u8), (3578 as i32), chan_hdl, val);
                }
            }
            {
                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d CH%2lu SCR0  0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_dump_ch_info\0".as_ptr()) as *const u8), (3578 as i32), chan_hdl, val);
                }
            }
        }
    }
    val = gsihal_read_reg_nk((((57 as i32)) as u32), ((*(gsi_ctx)).per).ee, ((chan_hdl) as u32));
    {
        { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d CH%2lu SCR1  0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_dump_ch_info\0".as_ptr()) as *const u8), (3581 as i32), chan_hdl, val);
 };
        if !(gsi_ctx).is_null() {
            {
                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d CH%2lu SCR1  0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_dump_ch_info\0".as_ptr()) as *const u8), (3581 as i32), chan_hdl, val);
                }
            }
            {
                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d CH%2lu SCR1  0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_dump_ch_info\0".as_ptr()) as *const u8), (3581 as i32), chan_hdl, val);
                }
            }
        }
    }
    val = gsihal_read_reg_nk((((58 as i32)) as u32), ((*(gsi_ctx)).per).ee, ((chan_hdl) as u32));
    {
        { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d CH%2lu SCR2  0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_dump_ch_info\0".as_ptr()) as *const u8), (3584 as i32), chan_hdl, val);
 };
        if !(gsi_ctx).is_null() {
            {
                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d CH%2lu SCR2  0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_dump_ch_info\0".as_ptr()) as *const u8), (3584 as i32), chan_hdl, val);
                }
            }
            {
                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d CH%2lu SCR2  0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_dump_ch_info\0".as_ptr()) as *const u8), (3584 as i32), chan_hdl, val);
                }
            }
        }
    }
    val = gsihal_read_reg_nk((((59 as i32)) as u32), ((*(gsi_ctx)).per).ee, ((chan_hdl) as u32));
    {
        { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d CH%2lu SCR3  0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_dump_ch_info\0".as_ptr()) as *const u8), (3587 as i32), chan_hdl, val);
 };
        if !(gsi_ctx).is_null() {
            {
                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d CH%2lu SCR3  0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_dump_ch_info\0".as_ptr()) as *const u8), (3587 as i32), chan_hdl, val);
                }
            }
            {
                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d CH%2lu SCR3  0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_dump_ch_info\0".as_ptr()) as *const u8), (3587 as i32), chan_hdl, val);
                }
            }
        }
    }
    if ((((*(gsi_ctx)).per).ver) >= ((((10 as i32)) as u32))) {
        val = gsihal_read_reg_nk((((60 as i32)) as u32), ((*(gsi_ctx)).per).ee, ((chan_hdl) as u32));
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d CH%2lu SCR4  0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_dump_ch_info\0".as_ptr()) as *const u8), (3591 as i32), chan_hdl, val);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d CH%2lu SCR4  0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_dump_ch_info\0".as_ptr()) as *const u8), (3591 as i32), chan_hdl, val);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d CH%2lu SCR4  0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_dump_ch_info\0".as_ptr()) as *const u8), (3591 as i32), chan_hdl, val);
                    }
                }
            }
        }
        val = gsihal_read_reg_nk((((61 as i32)) as u32), ((*(gsi_ctx)).per).ee, ((chan_hdl) as u32));
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d CH%2lu SCR5  0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_dump_ch_info\0".as_ptr()) as *const u8), (3594 as i32), chan_hdl, val);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d CH%2lu SCR5  0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_dump_ch_info\0".as_ptr()) as *const u8), (3594 as i32), chan_hdl, val);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d CH%2lu SCR5  0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_dump_ch_info\0".as_ptr()) as *const u8), (3594 as i32), chan_hdl, val);
                    }
                }
            }
        }
        val = gsihal_read_reg_nk((((62 as i32)) as u32), ((*(gsi_ctx)).per).ee, ((chan_hdl) as u32));
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d CH%2lu SCR6  0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_dump_ch_info\0".as_ptr()) as *const u8), (3597 as i32), chan_hdl, val);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d CH%2lu SCR6  0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_dump_ch_info\0".as_ptr()) as *const u8), (3597 as i32), chan_hdl, val);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d CH%2lu SCR6  0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_dump_ch_info\0".as_ptr()) as *const u8), (3597 as i32), chan_hdl, val);
                    }
                }
            }
        }
        val = gsihal_read_reg_nk((((63 as i32)) as u32), ((*(gsi_ctx)).per).ee, ((chan_hdl) as u32));
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d CH%2lu SCR7  0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_dump_ch_info\0".as_ptr()) as *const u8), (3600 as i32), chan_hdl, val);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d CH%2lu SCR7  0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_dump_ch_info\0".as_ptr()) as *const u8), (3600 as i32), chan_hdl, val);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d CH%2lu SCR7  0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_dump_ch_info\0".as_ptr()) as *const u8), (3600 as i32), chan_hdl, val);
                    }
                }
            }
        }
        val = gsihal_read_reg_nk((((64 as i32)) as u32), ((*(gsi_ctx)).per).ee, ((chan_hdl) as u32));
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d CH%2lu SCR8  0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_dump_ch_info\0".as_ptr()) as *const u8), (3603 as i32), chan_hdl, val);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d CH%2lu SCR8  0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_dump_ch_info\0".as_ptr()) as *const u8), (3603 as i32), chan_hdl, val);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d CH%2lu SCR8  0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_dump_ch_info\0".as_ptr()) as *const u8), (3603 as i32), chan_hdl, val);
                    }
                }
            }
        }
        val = gsihal_read_reg_nk((((65 as i32)) as u32), ((*(gsi_ctx)).per).ee, ((chan_hdl) as u32));
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d CH%2lu SCR9  0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_dump_ch_info\0".as_ptr()) as *const u8), (3606 as i32), chan_hdl, val);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d CH%2lu SCR9  0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_dump_ch_info\0".as_ptr()) as *const u8), (3606 as i32), chan_hdl, val);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d CH%2lu SCR9  0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_dump_ch_info\0".as_ptr()) as *const u8), (3606 as i32), chan_hdl, val);
                    }
                }
            }
        }
    }
    return;
}

// source line 3613
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsi_stop_channel(mut chan_hdl: u64) -> i32 {
    let mut op: u32 = 0 as u32;
    let mut res: i32 = 0 as i32;
    let mut val: u32 = 0 as u32;
    let mut ch_cmd: gsihal_reg_ee_n_gsi_ch_cmd = core::mem::zeroed::<gsihal_reg_ee_n_gsi_ch_cmd>();
    let mut ctx: *mut gsi_chan_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gsi_chan_ctx);
    let mut flags: u64 = 0 as u64;
    '__lbl_free_lock: {
        op = (((2 as i32)) as u32);
        if (!(!(gsi_ctx).is_null())) {
            { {
}
_printk(((b"\x013%s:%d gsi context not allocated\n\0".as_ptr()) as *const u8), ((b"gsi_stop_channel\0".as_ptr()) as *const u8), (3623 as i32)) };
            return ((8 as i32)).wrapping_neg();
        }
        if ((chan_hdl) >= ((((*(gsi_ctx)).max_ch) as u64))) {
            {
                { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d bad params chan_hdl=%lu\n\0".as_ptr()) as *const u8), ((b"gsi_stop_channel\0".as_ptr()) as *const u8), (3628 as i32), chan_hdl);
 };
                if !(gsi_ctx).is_null() {
                    {
                        if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d bad params chan_hdl=%lu\n\0".as_ptr()) as *const u8), ((b"gsi_stop_channel\0".as_ptr()) as *const u8), (3628 as i32), chan_hdl);
                        }
                    }
                    {
                        if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d bad params chan_hdl=%lu\n\0".as_ptr()) as *const u8), ((b"gsi_stop_channel\0".as_ptr()) as *const u8), (3628 as i32), chan_hdl);
                        }
                    }
                }
            }
            return ((6 as i32)).wrapping_neg();
        }
        ctx = (((((((&raw mut (*(gsi_ctx)).chan)) as *mut gsi_chan_ctx)).wrapping_offset((chan_hdl) as isize))) as *mut gsi_chan_ctx);
        if (((*(ctx)).state) == ((((3 as i32)) as u32))) {
            {
                {  };
                if !(gsi_ctx).is_null() {
                    {
                        if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d chan_hdl=%lu already stopped\n\0".as_ptr()) as *const u8), ((b"gsi_stop_channel\0".as_ptr()) as *const u8), (3635 as i32), chan_hdl);
                        }
                    }
                    {
                        if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d chan_hdl=%lu already stopped\n\0".as_ptr()) as *const u8), ((b"gsi_stop_channel\0".as_ptr()) as *const u8), (3635 as i32), chan_hdl);
                        }
                    }
                }
            }
            return (0 as i32);
        }
        if (((((((*(ctx)).state) != ((((2 as i32)) as u32)))) && ((((*(ctx)).state) != ((((4 as i32)) as u32)))))) && ((((*(ctx)).state) != ((((15 as i32)) as u32))))) {
            {
                { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d bad state %d\n\0".as_ptr()) as *const u8), ((b"gsi_stop_channel\0".as_ptr()) as *const u8), (3642 as i32), (*(ctx)).state);
 };
                if !(gsi_ctx).is_null() {
                    {
                        if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d bad state %d\n\0".as_ptr()) as *const u8), ((b"gsi_stop_channel\0".as_ptr()) as *const u8), (3642 as i32), (*(ctx)).state);
                        }
                    }
                    {
                        if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d bad state %d\n\0".as_ptr()) as *const u8), ((b"gsi_stop_channel\0".as_ptr()) as *const u8), (3642 as i32), (*(ctx)).state);
                        }
                    }
                }
            }
            return ((7 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*(gsi_ctx)).mlock)) as *mut mutex));
        reinit_completion((((&raw mut (*(ctx)).compl)) as *mut completion));
        val = gsihal_read_reg_n((((32 as i32)) as u32), ((*(gsi_ctx)).per).ee);
        if ((((!((*(ctx)).evtr).is_null()) && (((((*((*(ctx)).evtr)).props).intf) == ((((2 as i32)) as u32)))))) && (((val) != ((((1 as i32)) as u32))))) {
            {
                { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d GSI_EE_n_CNTXT_INTSET %d\n\0".as_ptr()) as *const u8), ((b"gsi_stop_channel\0".as_ptr()) as *const u8), (3654 as i32), val);
 };
                if !(gsi_ctx).is_null() {
                    {
                        if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d GSI_EE_n_CNTXT_INTSET %d\n\0".as_ptr()) as *const u8), ((b"gsi_stop_channel\0".as_ptr()) as *const u8), (3654 as i32), val);
                        }
                    }
                    {
                        if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d GSI_EE_n_CNTXT_INTSET %d\n\0".as_ptr()) as *const u8), ((b"gsi_stop_channel\0".as_ptr()) as *const u8), (3654 as i32), val);
                        }
                    }
                }
            }
            {
                __kabi_asm_gsim_gsi_37();
                {
                    {
                    }
                    core::hint::unreachable_unchecked();
                }
            }
        }
        { let __lp = ((&raw mut ((*((((&raw mut (*(gsi_ctx)).ch_dbg)) as *mut ch_debug_stats)).wrapping_offset((chan_hdl) as isize))).ch_stop)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        (ch_cmd).chid = ((chan_hdl) as u32);
        (ch_cmd).opcode = op;
        gsihal_write_reg_n_fields((((55 as i32)) as u32), ((*(gsi_ctx)).per).ee, (((((&raw mut (ch_cmd))) as *mut gsihal_reg_ee_n_gsi_ch_cmd)) as *const core::ffi::c_void));
        {
            {  };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d GSI Channel Stop, waiting for completion: 0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_stop_channel\0".as_ptr()) as *const u8), (3664 as i32), val);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d GSI Channel Stop, waiting for completion: 0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_stop_channel\0".as_ptr()) as *const u8), (3664 as i32), val);
                    }
                }
            }
        }
        gsi_channel_state_change_wait(chan_hdl, ctx, (((200 as i32)) as u32), op);
        if (((((*(ctx)).state) != ((((3 as i32)) as u32)))) && ((((*(ctx)).state) != ((((4 as i32)) as u32))))) {
            {
                { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d chan=%lu unexpected state=%u\n\0".as_ptr()) as *const u8), ((b"gsi_stop_channel\0".as_ptr()) as *const u8), (3671 as i32), chan_hdl, (*(ctx)).state);
 };
                if !(gsi_ctx).is_null() {
                    {
                        if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d chan=%lu unexpected state=%u\n\0".as_ptr()) as *const u8), ((b"gsi_stop_channel\0".as_ptr()) as *const u8), (3671 as i32), chan_hdl, (*(ctx)).state);
                        }
                    }
                    {
                        if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d chan=%lu unexpected state=%u\n\0".as_ptr()) as *const u8), ((b"gsi_stop_channel\0".as_ptr()) as *const u8), (3671 as i32), chan_hdl, (*(ctx)).state);
                        }
                    }
                }
            }
            gsi_dump_ch_info(chan_hdl);
            res = ((5 as i32)).wrapping_neg();
            {
                __kabi_asm_gsim_gsi_38();
                {
                    {
                    }
                    core::hint::unreachable_unchecked();
                }
            }
            break '__lbl_free_lock;
        }
        if (((*(ctx)).state) == ((((4 as i32)) as u32))) {
            {
                {  };
                if !(gsi_ctx).is_null() {
                    {
                        if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d chan=%lu busy try again\n\0".as_ptr()) as *const u8), ((b"gsi_stop_channel\0".as_ptr()) as *const u8), (3679 as i32), chan_hdl);
                        }
                    }
                    {
                        if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d chan=%lu busy try again\n\0".as_ptr()) as *const u8), ((b"gsi_stop_channel\0".as_ptr()) as *const u8), (3679 as i32), chan_hdl);
                        }
                    }
                }
            }
            res = ((12 as i32)).wrapping_neg();
            break '__lbl_free_lock;
        }
        if ((!((*(ctx)).evtr).is_null()) && (((((*((*(ctx)).evtr)).props).intr) == ((0 as u32))))) {
            {
                {
                    (1 as i32);
                    flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut ((*((*(ctx)).evtr)).ring).slock)) as *mut spinlock)));
                }
                {
                }
                {
                }
            }
            if ((((*(gsi_ctx)).per).ver) >= ((((10 as i32)) as u32))) {
                gsihal_write_reg_nk((((133 as i32)) as u32), ((*(gsi_ctx)).per).ee, gsihal_get_ch_reg_idx((((*((*(ctx)).evtr)).id) as u32)), gsihal_get_ch_reg_mask((((*((*(ctx)).evtr)).id) as u32)));
            } else {
                gsihal_write_reg_n((((20 as i32)) as u32), ((*(gsi_ctx)).per).ee, (((((1 as i32)) << (((((*((*(ctx)).evtr)).id) as i32)) as u32))) as u32));
            }
            spin_unlock_irqrestore((((&raw mut ((*((*(ctx)).evtr)).ring).slock)) as *mut spinlock), flags);
        }
        res = (0 as i32);
    } // label: free_lock
    mutex_unlock((((&raw mut (*(gsi_ctx)).mlock)) as *mut mutex));
    return res;
    0 as i32
}

// source line 3707
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsi_stop_db_channel(mut chan_hdl: u64) -> i32 {
    let mut op: u32 = 0 as u32;
    let mut res: i32 = 0 as i32;
    let mut ch_cmd: gsihal_reg_ee_n_gsi_ch_cmd = core::mem::zeroed::<gsihal_reg_ee_n_gsi_ch_cmd>();
    let mut ctx: *mut gsi_chan_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gsi_chan_ctx);
    '__lbl_free_lock: {
        op = (((11 as i32)) as u32);
        if (!(!(gsi_ctx).is_null())) {
            { {
}
_printk(((b"\x013%s:%d gsi context not allocated\n\0".as_ptr()) as *const u8), ((b"gsi_stop_db_channel\0".as_ptr()) as *const u8), (3715 as i32)) };
            return ((8 as i32)).wrapping_neg();
        }
        if ((chan_hdl) >= ((((*(gsi_ctx)).max_ch) as u64))) {
            {
                { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d bad params chan_hdl=%lu\n\0".as_ptr()) as *const u8), ((b"gsi_stop_db_channel\0".as_ptr()) as *const u8), (3720 as i32), chan_hdl);
 };
                if !(gsi_ctx).is_null() {
                    {
                        if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d bad params chan_hdl=%lu\n\0".as_ptr()) as *const u8), ((b"gsi_stop_db_channel\0".as_ptr()) as *const u8), (3720 as i32), chan_hdl);
                        }
                    }
                    {
                        if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d bad params chan_hdl=%lu\n\0".as_ptr()) as *const u8), ((b"gsi_stop_db_channel\0".as_ptr()) as *const u8), (3720 as i32), chan_hdl);
                        }
                    }
                }
            }
            return ((6 as i32)).wrapping_neg();
        }
        ctx = (((((((&raw mut (*(gsi_ctx)).chan)) as *mut gsi_chan_ctx)).wrapping_offset((chan_hdl) as isize))) as *mut gsi_chan_ctx);
        if (((*(ctx)).state) == ((((3 as i32)) as u32))) {
            {
                {  };
                if !(gsi_ctx).is_null() {
                    {
                        if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d chan_hdl=%lu already stopped\n\0".as_ptr()) as *const u8), ((b"gsi_stop_db_channel\0".as_ptr()) as *const u8), (3727 as i32), chan_hdl);
                        }
                    }
                    {
                        if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d chan_hdl=%lu already stopped\n\0".as_ptr()) as *const u8), ((b"gsi_stop_db_channel\0".as_ptr()) as *const u8), (3727 as i32), chan_hdl);
                        }
                    }
                }
            }
            return (0 as i32);
        }
        if (((((*(ctx)).state) != ((((2 as i32)) as u32)))) && ((((*(ctx)).state) != ((((4 as i32)) as u32))))) {
            {
                { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d bad state %d\n\0".as_ptr()) as *const u8), ((b"gsi_stop_db_channel\0".as_ptr()) as *const u8), (3733 as i32), (*(ctx)).state);
 };
                if !(gsi_ctx).is_null() {
                    {
                        if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d bad state %d\n\0".as_ptr()) as *const u8), ((b"gsi_stop_db_channel\0".as_ptr()) as *const u8), (3733 as i32), (*(ctx)).state);
                        }
                    }
                    {
                        if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d bad state %d\n\0".as_ptr()) as *const u8), ((b"gsi_stop_db_channel\0".as_ptr()) as *const u8), (3733 as i32), (*(ctx)).state);
                        }
                    }
                }
            }
            return ((7 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*(gsi_ctx)).mlock)) as *mut mutex));
        reinit_completion((((&raw mut (*(ctx)).compl)) as *mut completion));
        { let __lp = ((&raw mut ((*((((&raw mut (*(gsi_ctx)).ch_dbg)) as *mut ch_debug_stats)).wrapping_offset((chan_hdl) as isize))).ch_db_stop)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        (ch_cmd).chid = ((chan_hdl) as u32);
        (ch_cmd).opcode = op;
        gsihal_write_reg_n_fields((((55 as i32)) as u32), ((*(gsi_ctx)).per).ee, (((((&raw mut (ch_cmd))) as *mut gsihal_reg_ee_n_gsi_ch_cmd)) as *const core::ffi::c_void));
        res = ((wait_for_completion_timeout((((&raw mut (*(ctx)).compl)) as *mut completion), msecs_to_jiffies((((200 as i32)) as u32)))) as i32);
        if ((res) == ((0 as i32))) {
            {
                { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d chan_hdl=%lu timed out\n\0".as_ptr()) as *const u8), ((b"gsi_stop_db_channel\0".as_ptr()) as *const u8), (3748 as i32), chan_hdl);
 };
                if !(gsi_ctx).is_null() {
                    {
                        if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d chan_hdl=%lu timed out\n\0".as_ptr()) as *const u8), ((b"gsi_stop_db_channel\0".as_ptr()) as *const u8), (3748 as i32), chan_hdl);
                        }
                    }
                    {
                        if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d chan_hdl=%lu timed out\n\0".as_ptr()) as *const u8), ((b"gsi_stop_db_channel\0".as_ptr()) as *const u8), (3748 as i32), chan_hdl);
                        }
                    }
                }
            }
            res = ((11 as i32)).wrapping_neg();
            break '__lbl_free_lock;
        }
        if (((((*(ctx)).state) != ((((3 as i32)) as u32)))) && ((((*(ctx)).state) != ((((4 as i32)) as u32))))) {
            {
                { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d chan=%lu unexpected state=%u\n\0".as_ptr()) as *const u8), ((b"gsi_stop_db_channel\0".as_ptr()) as *const u8), (3755 as i32), chan_hdl, (*(ctx)).state);
 };
                if !(gsi_ctx).is_null() {
                    {
                        if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d chan=%lu unexpected state=%u\n\0".as_ptr()) as *const u8), ((b"gsi_stop_db_channel\0".as_ptr()) as *const u8), (3755 as i32), chan_hdl, (*(ctx)).state);
                        }
                    }
                    {
                        if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d chan=%lu unexpected state=%u\n\0".as_ptr()) as *const u8), ((b"gsi_stop_db_channel\0".as_ptr()) as *const u8), (3755 as i32), chan_hdl, (*(ctx)).state);
                        }
                    }
                }
            }
            res = ((5 as i32)).wrapping_neg();
            break '__lbl_free_lock;
        }
        if (((*(ctx)).state) == ((((4 as i32)) as u32))) {
            {
                { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d chan=%lu busy try again\n\0".as_ptr()) as *const u8), ((b"gsi_stop_db_channel\0".as_ptr()) as *const u8), (3761 as i32), chan_hdl);
 };
                if !(gsi_ctx).is_null() {
                    {
                        if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d chan=%lu busy try again\n\0".as_ptr()) as *const u8), ((b"gsi_stop_db_channel\0".as_ptr()) as *const u8), (3761 as i32), chan_hdl);
                        }
                    }
                    {
                        if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d chan=%lu busy try again\n\0".as_ptr()) as *const u8), ((b"gsi_stop_db_channel\0".as_ptr()) as *const u8), (3761 as i32), chan_hdl);
                        }
                    }
                }
            }
            res = ((12 as i32)).wrapping_neg();
            break '__lbl_free_lock;
        }
        res = (0 as i32);
    } // label: free_lock
    mutex_unlock((((&raw mut (*(gsi_ctx)).mlock)) as *mut mutex));
    return res;
    0 as i32
}

// source line 3774
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsi_reset_channel(mut chan_hdl: u64) -> i32 {
    let mut op: u32 = 0 as u32;
    let mut res: i32 = 0 as i32;
    let mut ch_cmd: gsihal_reg_ee_n_gsi_ch_cmd = core::mem::zeroed::<gsihal_reg_ee_n_gsi_ch_cmd>();
    let mut ctx: *mut gsi_chan_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gsi_chan_ctx);
    let mut reset_done: bool = false;
    let mut retry_cnt: u32 = 0 as u32;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                op = (((9 as i32)) as u32);
                reset_done = ((0 as i32)) != 0;
                retry_cnt = (0 as u32);
                if (!(!(gsi_ctx).is_null())) {
                    { {
}
_printk(((b"\x013%s:%d gsi context not allocated\n\0".as_ptr()) as *const u8), ((b"gsi_reset_channel\0".as_ptr()) as *const u8), (3784 as i32)) };
                    return ((8 as i32)).wrapping_neg();
                }
                if ((chan_hdl) >= ((((*(gsi_ctx)).max_ch) as u64))) {
                    {
                        { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d bad params chan_hdl=%lu\n\0".as_ptr()) as *const u8), ((b"gsi_reset_channel\0".as_ptr()) as *const u8), (3789 as i32), chan_hdl);
 };
                        if !(gsi_ctx).is_null() {
                            {
                                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d bad params chan_hdl=%lu\n\0".as_ptr()) as *const u8), ((b"gsi_reset_channel\0".as_ptr()) as *const u8), (3789 as i32), chan_hdl);
                                }
                            }
                            {
                                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d bad params chan_hdl=%lu\n\0".as_ptr()) as *const u8), ((b"gsi_reset_channel\0".as_ptr()) as *const u8), (3789 as i32), chan_hdl);
                                }
                            }
                        }
                    }
                    return ((6 as i32)).wrapping_neg();
                }
                ctx = (((((((&raw mut (*(gsi_ctx)).chan)) as *mut gsi_chan_ctx)).wrapping_offset((chan_hdl) as isize))) as *mut gsi_chan_ctx);
                if (((((*(ctx)).state) != ((((3 as i32)) as u32)))) && ((((*(ctx)).state) != ((((1 as i32)) as u32))))) {
                    {
                        { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d bad state %d\n\0".as_ptr()) as *const u8), ((b"gsi_reset_channel\0".as_ptr()) as *const u8), (3802 as i32), (*(ctx)).state);
 };
                        if !(gsi_ctx).is_null() {
                            {
                                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d bad state %d\n\0".as_ptr()) as *const u8), ((b"gsi_reset_channel\0".as_ptr()) as *const u8), (3802 as i32), (*(ctx)).state);
                                }
                            }
                            {
                                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d bad state %d\n\0".as_ptr()) as *const u8), ((b"gsi_reset_channel\0".as_ptr()) as *const u8), (3802 as i32), (*(ctx)).state);
                                }
                            }
                        }
                    }
                    return ((7 as i32)).wrapping_neg();
                }
                mutex_lock((((&raw mut (*(gsi_ctx)).mlock)) as *mut mutex));
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: reset
            1 => {
                reinit_completion((((&raw mut (*(ctx)).compl)) as *mut completion));
                { let __lp = ((&raw mut ((*((((&raw mut (*(gsi_ctx)).ch_dbg)) as *mut ch_debug_stats)).wrapping_offset((chan_hdl) as isize))).ch_reset)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                (ch_cmd).chid = ((chan_hdl) as u32);
                (ch_cmd).opcode = op;
                gsihal_write_reg_n_fields((((55 as i32)) as u32), ((*(gsi_ctx)).per).ee, (((((&raw mut (ch_cmd))) as *mut gsihal_reg_ee_n_gsi_ch_cmd)) as *const core::ffi::c_void));
                res = ((wait_for_completion_timeout((((&raw mut (*(ctx)).compl)) as *mut completion), (((1500 as i32)) as u64))) as i32);
                if ((res) == ((0 as i32))) {
                    {
                        { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d chan_hdl=%lu timed out\n\0".as_ptr()) as *const u8), ((b"gsi_reset_channel\0".as_ptr()) as *const u8), (3817 as i32), chan_hdl);
 };
                        if !(gsi_ctx).is_null() {
                            {
                                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d chan_hdl=%lu timed out\n\0".as_ptr()) as *const u8), ((b"gsi_reset_channel\0".as_ptr()) as *const u8), (3817 as i32), chan_hdl);
                                }
                            }
                            {
                                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d chan_hdl=%lu timed out\n\0".as_ptr()) as *const u8), ((b"gsi_reset_channel\0".as_ptr()) as *const u8), (3817 as i32), chan_hdl);
                                }
                            }
                        }
                    }
                    mutex_unlock((((&raw mut (*(gsi_ctx)).mlock)) as *mut mutex));
                    return ((11 as i32)).wrapping_neg();
                }
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: revrfy_chnlstate
            2 => {
                if (((*(ctx)).state) != ((((1 as i32)) as u32))) {
                    {
                        { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d chan_hdl=%lu unexpected state=%u\n\0".as_ptr()) as *const u8), ((b"gsi_reset_channel\0".as_ptr()) as *const u8), (3825 as i32), chan_hdl, (*(ctx)).state);
 };
                        if !(gsi_ctx).is_null() {
                            {
                                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d chan_hdl=%lu unexpected state=%u\n\0".as_ptr()) as *const u8), ((b"gsi_reset_channel\0".as_ptr()) as *const u8), (3825 as i32), chan_hdl, (*(ctx)).state);
                                }
                            }
                            {
                                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d chan_hdl=%lu unexpected state=%u\n\0".as_ptr()) as *const u8), ((b"gsi_reset_channel\0".as_ptr()) as *const u8), (3825 as i32), chan_hdl, (*(ctx)).state);
                                }
                            }
                        }
                    }
                    { let __old = retry_cnt; let __nv = (__old).wrapping_add(1); retry_cnt = __nv; __old };
                    if ((retry_cnt) <= ((((10 as i32)) as u32))) {
                        usleep_range((((1000 as i32)) as u64), (((2000 as i32)) as u64));
                        __kforge_lbl = 2; continue '__kforge_sm;
                    }
                    {
                        __kabi_asm_gsim_gsi_39();
                        {
                            {
                            }
                            core::hint::unreachable_unchecked();
                        }
                    }
                }
                if ((((*(gsi_ctx)).per).ver) >= ((((4 as i32)) as u32))) {
                    reset_done = ((1 as i32)) != 0;
                }
                if ((((((*(ctx)).props).dir) == ((0 as u32)))) && ((!(reset_done)))) {
                    usleep_range((((1000 as i32)) as u64), (((2000 as i32)) as u64));
                    reset_done = ((1 as i32)) != 0;
                    __kforge_lbl = 1; continue '__kforge_sm;
                }
                if (((*(ctx)).props).cleanup_cb).is_some() {
                    gsi_cleanup_xfer_user_data(chan_hdl, ((*(ctx)).props).cleanup_cb);
                }
                gsi_program_chan_ctx((((&raw mut (*(ctx)).props)) as *mut gsi_chan_props), ((*(gsi_ctx)).per).ee, (((if !((*(ctx)).evtr).is_null() { (((*((*(ctx)).evtr)).id) as i32) } else { (255 as i32) })) as u8));
                gsi_init_chan_ring((((&raw mut (*(ctx)).props)) as *mut gsi_chan_props), (((&raw mut (*(ctx)).ring)) as *mut gsi_ring_ctx));
                __gsi_write_channel_scratch(chan_hdl, (*(ctx)).scratch);
                mutex_unlock((((&raw mut (*(gsi_ctx)).mlock)) as *mut mutex));
                return (0 as i32);
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 3869
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsi_dealloc_channel(mut chan_hdl: u64) -> i32 {
    let mut op: u32 = (((10 as i32)) as u32);
    let mut res: i32 = 0 as i32;
    let mut ch_cmd: gsihal_reg_ee_n_gsi_ch_cmd = core::mem::zeroed::<gsihal_reg_ee_n_gsi_ch_cmd>();
    let mut ctx: *mut gsi_chan_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gsi_chan_ctx);
    if (!(!(gsi_ctx).is_null())) {
        { {
}
_printk(((b"\x013%s:%d gsi context not allocated\n\0".as_ptr()) as *const u8), ((b"gsi_dealloc_channel\0".as_ptr()) as *const u8), (3877 as i32)) };
        return ((8 as i32)).wrapping_neg();
    }
    if ((chan_hdl) >= ((((*(gsi_ctx)).max_ch) as u64))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d bad params chan_hdl=%lu\n\0".as_ptr()) as *const u8), ((b"gsi_dealloc_channel\0".as_ptr()) as *const u8), (3882 as i32), chan_hdl);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d bad params chan_hdl=%lu\n\0".as_ptr()) as *const u8), ((b"gsi_dealloc_channel\0".as_ptr()) as *const u8), (3882 as i32), chan_hdl);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d bad params chan_hdl=%lu\n\0".as_ptr()) as *const u8), ((b"gsi_dealloc_channel\0".as_ptr()) as *const u8), (3882 as i32), chan_hdl);
                    }
                }
            }
        }
        return ((6 as i32)).wrapping_neg();
    }
    ctx = (((((((&raw mut (*(gsi_ctx)).chan)) as *mut gsi_chan_ctx)).wrapping_offset((chan_hdl) as isize))) as *mut gsi_chan_ctx);
    if (((*(ctx)).state) != ((((1 as i32)) as u32))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d bad state %d\n\0".as_ptr()) as *const u8), ((b"gsi_dealloc_channel\0".as_ptr()) as *const u8), (3889 as i32), (*(ctx)).state);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d bad state %d\n\0".as_ptr()) as *const u8), ((b"gsi_dealloc_channel\0".as_ptr()) as *const u8), (3889 as i32), (*(ctx)).state);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d bad state %d\n\0".as_ptr()) as *const u8), ((b"gsi_dealloc_channel\0".as_ptr()) as *const u8), (3889 as i32), (*(ctx)).state);
                    }
                }
            }
        }
        return ((7 as i32)).wrapping_neg();
    }
    if ((((*(gsi_ctx)).per).ver) != ((((5 as i32)) as u32))) {
        mutex_lock((((&raw mut (*(gsi_ctx)).mlock)) as *mut mutex));
        reinit_completion((((&raw mut (*(ctx)).compl)) as *mut completion));
        { let __lp = ((&raw mut ((*((((&raw mut (*(gsi_ctx)).ch_dbg)) as *mut ch_debug_stats)).wrapping_offset((chan_hdl) as isize))).ch_de_alloc)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        (ch_cmd).chid = ((chan_hdl) as u32);
        (ch_cmd).opcode = op;
        gsihal_write_reg_n_fields((((55 as i32)) as u32), ((*(gsi_ctx)).per).ee, (((((&raw mut (ch_cmd))) as *mut gsihal_reg_ee_n_gsi_ch_cmd)) as *const core::ffi::c_void));
        res = ((wait_for_completion_timeout((((&raw mut (*(ctx)).compl)) as *mut completion), (((1500 as i32)) as u64))) as i32);
        if ((res) == ((0 as i32))) {
            {
                { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d chan_hdl=%lu timed out\n\0".as_ptr()) as *const u8), ((b"gsi_dealloc_channel\0".as_ptr()) as *const u8), (3905 as i32), chan_hdl);
 };
                if !(gsi_ctx).is_null() {
                    {
                        if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d chan_hdl=%lu timed out\n\0".as_ptr()) as *const u8), ((b"gsi_dealloc_channel\0".as_ptr()) as *const u8), (3905 as i32), chan_hdl);
                        }
                    }
                    {
                        if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d chan_hdl=%lu timed out\n\0".as_ptr()) as *const u8), ((b"gsi_dealloc_channel\0".as_ptr()) as *const u8), (3905 as i32), chan_hdl);
                        }
                    }
                }
            }
            mutex_unlock((((&raw mut (*(gsi_ctx)).mlock)) as *mut mutex));
            return ((11 as i32)).wrapping_neg();
        }
        if (((*(ctx)).state) != ((0 as u32))) {
            {
                { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d chan_hdl=%lu unexpected state=%u\n\0".as_ptr()) as *const u8), ((b"gsi_dealloc_channel\0".as_ptr()) as *const u8), (3911 as i32), chan_hdl, (*(ctx)).state);
 };
                if !(gsi_ctx).is_null() {
                    {
                        if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d chan_hdl=%lu unexpected state=%u\n\0".as_ptr()) as *const u8), ((b"gsi_dealloc_channel\0".as_ptr()) as *const u8), (3911 as i32), chan_hdl, (*(ctx)).state);
                        }
                    }
                    {
                        if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d chan_hdl=%lu unexpected state=%u\n\0".as_ptr()) as *const u8), ((b"gsi_dealloc_channel\0".as_ptr()) as *const u8), (3911 as i32), chan_hdl, (*(ctx)).state);
                        }
                    }
                }
            }
            {
                __kabi_asm_gsim_gsi_40();
                {
                    {
                    }
                    core::hint::unreachable_unchecked();
                }
            }
        }
        mutex_unlock((((&raw mut (*(gsi_ctx)).mlock)) as *mut mutex));
    } else {
        mutex_lock((((&raw mut (*(gsi_ctx)).mlock)) as *mut mutex));
        {
            {  };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d In GSI_VER_2_2 channel deallocation not supported\n\0".as_ptr()) as *const u8), ((b"gsi_dealloc_channel\0".as_ptr()) as *const u8), (3919 as i32));
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d In GSI_VER_2_2 channel deallocation not supported\n\0".as_ptr()) as *const u8), ((b"gsi_dealloc_channel\0".as_ptr()) as *const u8), (3919 as i32));
                    }
                }
            }
        }
        (*(ctx)).state = (0 as u32);
        {
            {  };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d chan_hdl=%lu Channel state = %u\n\0".as_ptr()) as *const u8), ((b"gsi_dealloc_channel\0".as_ptr()) as *const u8), (3922 as i32), chan_hdl, (*(ctx)).state);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d chan_hdl=%lu Channel state = %u\n\0".as_ptr()) as *const u8), ((b"gsi_dealloc_channel\0".as_ptr()) as *const u8), (3922 as i32), chan_hdl, (*(ctx)).state);
                    }
                }
            }
        }
        mutex_unlock((((&raw mut (*(gsi_ctx)).mlock)) as *mut mutex));
    }
    devm_kfree((*(gsi_ctx)).dev, (((*(ctx)).user_data) as *const core::ffi::c_void));
    (*(ctx)).allocated = ((0 as i32)) != 0;
    if ((!((*(ctx)).evtr).is_null()) && (((((*(ctx)).props).prot) != ((((5 as i32)) as u32))))) {
        atomic_dec((((&raw mut (*((*(ctx)).evtr)).chan_ref_cnt)) as *mut atomic_t));
        { let __lp = ((&raw mut (*((*(ctx)).evtr)).num_of_chan_allocated)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    }
    atomic_dec((((&raw mut (*(gsi_ctx)).num_chan)) as *mut atomic_t));
    if ((((*(ctx)).props).prot) == ((((5 as i32)) as u32))) {
        ((*(gsi_ctx)).coal_info).ch_id = (((36 as i32)) as u8);
        ((*(gsi_ctx)).coal_info).evchid = (((31 as i32)) as u8);
    }
    return (0 as i32);
}

// source line 3941
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsi_update_ch_dp_stats(mut ctx: *mut gsi_chan_ctx, mut used: u16) {
    let mut now: u64 = ((jiffies_to_msecs(core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64))) as u64);
    let mut elapsed: u64 = 0 as u64;
    if ((((used) as i32)) == ((0 as i32))) {
        elapsed = ((now).wrapping_sub((((*(ctx)).stats).dp).last_timestamp));
        if (((((*(ctx)).stats).dp).empty_time) < (elapsed)) {
            (((*(ctx)).stats).dp).empty_time = elapsed;
        }
    }
    if ((((used) as i32)) <= ({ let __a: i32 = ((((*(ctx)).props).max_re_expected) as i32); let __b: i32 = (3 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b })) {
        { let __lp = ((&raw mut (((*(ctx)).stats).dp).ch_below_lo)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
    } else {
        if ((((used) as i32)) <= ({ let __a: i32 = (((2 as i32)).wrapping_mul(((((*(ctx)).props).max_re_expected) as i32))); let __b: i32 = (3 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b })) {
            { let __lp = ((&raw mut (((*(ctx)).stats).dp).ch_below_hi)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
        } else {
            { let __lp = ((&raw mut (((*(ctx)).stats).dp).ch_above_hi)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
        }
    }
    (((*(ctx)).stats).dp).last_timestamp = now;
}

// source line 3961
unsafe extern "C" fn __gsi_query_channel_free_re(mut ctx: *mut gsi_chan_ctx, mut num_free_re: *mut u16) {
    let mut start: u16 = 0 as u16;
    let mut end: u16 = 0 as u16;
    let mut rp: u64 = 0 as u64;
    let mut ee: i32 = ((((*(gsi_ctx)).per).ee) as i32);
    let mut used: u16 = 0 as u16;
    { let mut __ret_warn_on: i32 = (((!((!(((((*(ctx)).props).prot) != ((((2 as i32)) as u32)))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_gsim_gsi_41();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    if (!(!((*(ctx)).evtr).is_null())) {
        rp = ((gsihal_read_reg_nk((((66 as i32)) as u32), ((ee) as u32), ((((*(ctx)).props).ch_id) as u32))) as u64);
        { let __old = rp; let __nv = (__old | (((((*(ctx)).ring).rp) & ((18446744069414584320 as u64))))); rp = __nv; __nv };
        ((*(ctx)).ring).rp = rp;
    } else {
        rp = ((*(ctx)).ring).rp_local;
    }
    start = gsi_find_idx_from_addr((((&raw mut (*(ctx)).ring)) as *mut gsi_ring_ctx), rp);
    end = gsi_find_idx_from_addr((((&raw mut (*(ctx)).ring)) as *mut gsi_ring_ctx), ((*(ctx)).ring).wp_local);
    if ((((end) as i32)) >= (((start) as i32))) {
        used = ((((((end) as i32)).wrapping_sub(((start) as i32)))) as u16);
    } else {
        used = ((((((((((*(ctx)).ring).max_num_elem) as i32)).wrapping_add((1 as i32)))).wrapping_sub(((((start) as i32)).wrapping_sub(((end) as i32)))))) as u16);
    }
    (*(num_free_re)) = ((((((((*(ctx)).ring).max_num_elem) as i32)).wrapping_sub(((used) as i32)))) as u16);
}

// source line 3992
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsi_query_channel_info(mut chan_hdl: u64, mut info: *mut gsi_chan_info) -> i32 {
    let mut ctx: *mut gsi_chan_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gsi_chan_ctx);
    let mut slock: *mut spinlock = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spinlock);
    let mut flags: u64 = 0 as u64;
    let mut rp: u64 = 0 as u64;
    let mut wp: u64 = 0 as u64;
    let mut ee: i32 = 0 as i32;
    if (!(!(gsi_ctx).is_null())) {
        { {
}
_printk(((b"\x013%s:%d gsi context not allocated\n\0".as_ptr()) as *const u8), ((b"gsi_query_channel_info\0".as_ptr()) as *const u8), (4003 as i32)) };
        return ((8 as i32)).wrapping_neg();
    }
    if ((((chan_hdl) >= ((((*(gsi_ctx)).max_ch) as u64)))) || ((!(!(info).is_null())))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d bad params chan_hdl=%lu info=%pK\n\0".as_ptr()) as *const u8), ((b"gsi_query_channel_info\0".as_ptr()) as *const u8), (4008 as i32), chan_hdl, info);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d bad params chan_hdl=%lu info=%pK\n\0".as_ptr()) as *const u8), ((b"gsi_query_channel_info\0".as_ptr()) as *const u8), (4008 as i32), chan_hdl, info);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d bad params chan_hdl=%lu info=%pK\n\0".as_ptr()) as *const u8), ((b"gsi_query_channel_info\0".as_ptr()) as *const u8), (4008 as i32), chan_hdl, info);
                    }
                }
            }
        }
        return ((6 as i32)).wrapping_neg();
    }
    ctx = (((((((&raw mut (*(gsi_ctx)).chan)) as *mut gsi_chan_ctx)).wrapping_offset((chan_hdl) as isize))) as *mut gsi_chan_ctx);
    if !((*(ctx)).evtr).is_null() {
        slock = (((&raw mut ((*((*(ctx)).evtr)).ring).slock)) as *mut spinlock);
        (*(info)).evt_valid = ((1 as i32)) != 0;
    } else {
        slock = (((&raw mut ((*(ctx)).ring).slock)) as *mut spinlock);
        (*(info)).evt_valid = ((0 as i32)) != 0;
    }
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check(slock));
        }
        {
        }
        {
        }
    }
    ee = ((((*(gsi_ctx)).per).ee) as i32);
    rp = ((gsihal_read_reg_nk((((66 as i32)) as u32), ((ee) as u32), ((((*(ctx)).props).ch_id) as u32))) as u64);
    { let __old = rp; let __nv = (__old | (((((gsihal_read_reg_nk((((67 as i32)) as u32), ((ee) as u32), ((((*(ctx)).props).ch_id) as u32))) as u64)) << (((32 as i32)) as u32)))); rp = __nv; __nv };
    ((*(ctx)).ring).rp = rp;
    (*(info)).rp = rp;
    wp = ((gsihal_read_reg_nk((((68 as i32)) as u32), ((ee) as u32), ((((*(ctx)).props).ch_id) as u32))) as u64);
    { let __old = wp; let __nv = (__old | (((((gsihal_read_reg_nk((((69 as i32)) as u32), ((ee) as u32), ((((*(ctx)).props).ch_id) as u32))) as u64)) << (((32 as i32)) as u32)))); wp = __nv; __nv };
    ((*(ctx)).ring).wp = wp;
    (*(info)).wp = wp;
    if (*(info)).evt_valid {
        rp = ((gsihal_read_reg_nk((((71 as i32)) as u32), ((ee) as u32), (((*((*(ctx)).evtr)).id) as u32))) as u64);
        { let __old = rp; let __nv = (__old | (((((gsihal_read_reg_nk((((72 as i32)) as u32), ((ee) as u32), (((*((*(ctx)).evtr)).id) as u32))) as u64)) << (((32 as i32)) as u32)))); rp = __nv; __nv };
        (*(info)).evt_rp = rp;
        wp = ((gsihal_read_reg_nk((((73 as i32)) as u32), ((ee) as u32), (((*((*(ctx)).evtr)).id) as u32))) as u64);
        { let __old = wp; let __nv = (__old | (((((gsihal_read_reg_nk((((74 as i32)) as u32), ((ee) as u32), (((*((*(ctx)).evtr)).id) as u32))) as u64)) << (((32 as i32)) as u32)))); wp = __nv; __nv };
        (*(info)).evt_wp = wp;
    }
    spin_unlock_irqrestore(slock, flags);
    {
        {  };
        if !(gsi_ctx).is_null() {
            {
                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d ch=%lu RP=0x%llx WP=0x%llx ev_valid=%d ERP=0x%llx EWP=0x%llx\n\0".as_ptr()) as *const u8), ((b"gsi_query_channel_info\0".as_ptr()) as *const u8), (4056 as i32), chan_hdl, (*(info)).rp, (*(info)).wp, (((*(info)).evt_valid) as i32), (*(info)).evt_rp, (*(info)).evt_wp);
                }
            }
            {
                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d ch=%lu RP=0x%llx WP=0x%llx ev_valid=%d ERP=0x%llx EWP=0x%llx\n\0".as_ptr()) as *const u8), ((b"gsi_query_channel_info\0".as_ptr()) as *const u8), (4056 as i32), chan_hdl, (*(info)).rp, (*(info)).wp, (((*(info)).evt_valid) as i32), (*(info)).evt_rp, (*(info)).evt_wp);
                }
            }
        }
    }
    return (0 as i32);
}

// source line 4062
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsi_is_teth_channel_empty(mut chan_hdl: u64, mut is_empty: *mut bool) -> i32 {
    let mut rp: u32 = 0 as u32;
    let mut wp: u32 = 0 as u32;
    if (!(!(gsi_ctx).is_null())) {
        { {
}
_printk(((b"\x013%s:%d gsi context not allocated\n\0".as_ptr()) as *const u8), ((b"gsi_is_teth_channel_empty\0".as_ptr()) as *const u8), (4068 as i32)) };
        return ((8 as i32)).wrapping_neg();
    }
    if ((((chan_hdl) >= ((((*(gsi_ctx)).max_ch) as u64)))) || ((!(!(is_empty).is_null())))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d bad params chan_hdl=%lu is_empty=%pK\n\0".as_ptr()) as *const u8), ((b"gsi_is_teth_channel_empty\0".as_ptr()) as *const u8), (4074 as i32), chan_hdl, is_empty);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d bad params chan_hdl=%lu is_empty=%pK\n\0".as_ptr()) as *const u8), ((b"gsi_is_teth_channel_empty\0".as_ptr()) as *const u8), (4074 as i32), chan_hdl, is_empty);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d bad params chan_hdl=%lu is_empty=%pK\n\0".as_ptr()) as *const u8), ((b"gsi_is_teth_channel_empty\0".as_ptr()) as *const u8), (4074 as i32), chan_hdl, is_empty);
                    }
                }
            }
        }
        return ((6 as i32)).wrapping_neg();
    }
    rp = gsihal_read_reg_nk((((66 as i32)) as u32), ((*(gsi_ctx)).per).ee, ((chan_hdl) as u32));
    rp = ((rp) & ((((1048575 as i32)) as u32)));
    wp = gsihal_read_reg_nk((((121 as i32)) as u32), ((*(gsi_ctx)).per).ee, ((chan_hdl) as u32));
    if ((rp) == (wp)) {
        {
            {  };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d Teth channel empty ch=%lu rp = 0x%x wp = 0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_is_teth_channel_empty\0".as_ptr()) as *const u8), (4085 as i32), chan_hdl, rp, wp);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d Teth channel empty ch=%lu rp = 0x%x wp = 0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_is_teth_channel_empty\0".as_ptr()) as *const u8), (4085 as i32), chan_hdl, rp, wp);
                    }
                }
            }
        }
        (*(is_empty)) = ((1 as i32)) != 0;
    } else {
        {
            {  };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d Teth channel not empty ch=%lu rp = 0x%x wp = 0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_is_teth_channel_empty\0".as_ptr()) as *const u8), (4089 as i32), chan_hdl, rp, wp);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d Teth channel not empty ch=%lu rp = 0x%x wp = 0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_is_teth_channel_empty\0".as_ptr()) as *const u8), (4089 as i32), chan_hdl, rp, wp);
                    }
                }
            }
        }
        (*(is_empty)) = ((0 as i32)) != 0;
    }
    return (0 as i32);
}

// source line 4097
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsi_is_channel_empty(mut chan_hdl: u64, mut is_empty: *mut bool) -> i32 {
    let mut ctx: *mut gsi_chan_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gsi_chan_ctx);
    let mut ev_ctx: *mut gsi_evt_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gsi_evt_ctx);
    let mut slock: *mut spinlock = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spinlock);
    let mut flags: u64 = 0 as u64;
    let mut rp: u64 = 0 as u64;
    let mut wp: u64 = 0 as u64;
    let mut rp_local: u64 = 0 as u64;
    let mut ee: i32 = 0 as i32;
    if (!(!(gsi_ctx).is_null())) {
        { {
}
_printk(((b"\x013%s:%d gsi context not allocated\n\0".as_ptr()) as *const u8), ((b"gsi_is_channel_empty\0".as_ptr()) as *const u8), (4109 as i32)) };
        return ((8 as i32)).wrapping_neg();
    }
    if ((((chan_hdl) >= ((((*(gsi_ctx)).max_ch) as u64)))) || ((!(!(is_empty).is_null())))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d bad params chan_hdl=%lu is_empty=%pK\n\0".as_ptr()) as *const u8), ((b"gsi_is_channel_empty\0".as_ptr()) as *const u8), (4115 as i32), chan_hdl, is_empty);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d bad params chan_hdl=%lu is_empty=%pK\n\0".as_ptr()) as *const u8), ((b"gsi_is_channel_empty\0".as_ptr()) as *const u8), (4115 as i32), chan_hdl, is_empty);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d bad params chan_hdl=%lu is_empty=%pK\n\0".as_ptr()) as *const u8), ((b"gsi_is_channel_empty\0".as_ptr()) as *const u8), (4115 as i32), chan_hdl, is_empty);
                    }
                }
            }
        }
        return ((6 as i32)).wrapping_neg();
    }
    ctx = (((((((&raw mut (*(gsi_ctx)).chan)) as *mut gsi_chan_ctx)).wrapping_offset((chan_hdl) as isize))) as *mut gsi_chan_ctx);
    ee = ((((*(gsi_ctx)).per).ee) as i32);
    if ((((((*(ctx)).props).prot) != ((((2 as i32)) as u32)))) && (((((*(ctx)).props).prot) != ((((5 as i32)) as u32))))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d op not supported for protocol %u\n\0".as_ptr()) as *const u8), ((b"gsi_is_channel_empty\0".as_ptr()) as *const u8), (4124 as i32), ((*(ctx)).props).prot);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d op not supported for protocol %u\n\0".as_ptr()) as *const u8), ((b"gsi_is_channel_empty\0".as_ptr()) as *const u8), (4124 as i32), ((*(ctx)).props).prot);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d op not supported for protocol %u\n\0".as_ptr()) as *const u8), ((b"gsi_is_channel_empty\0".as_ptr()) as *const u8), (4124 as i32), ((*(ctx)).props).prot);
                    }
                }
            }
        }
        return ((7 as i32)).wrapping_neg();
    }
    if !((*(ctx)).evtr).is_null() {
        slock = (((&raw mut ((*((*(ctx)).evtr)).ring).slock)) as *mut spinlock);
    } else {
        slock = (((&raw mut ((*(ctx)).ring).slock)) as *mut spinlock);
    }
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check(slock));
        }
        {
        }
        {
        }
    }
    if ((((((*(ctx)).props).dir) == ((0 as u32)))) && (!((*(ctx)).evtr).is_null())) {
        ev_ctx = (((((((&raw mut (*(gsi_ctx)).evtr)) as *mut gsi_evt_ctx)).wrapping_offset(((*((*(ctx)).evtr)).id) as isize))) as *mut gsi_evt_ctx);
        rp = ((((*(ev_ctx)).props).gsi_read_event_ring_rp).unwrap_unchecked())((((&raw mut (*(ev_ctx)).props)) as *mut gsi_evt_ring_props), (*(ev_ctx)).id, ee);
        { let __old = rp; let __nv = (__old | (((((*((*(ctx)).evtr)).ring).rp) & ((18446744069414584320 as u64))))); rp = __nv; __nv };
        ((*((*(ctx)).evtr)).ring).rp = rp;
        wp = ((gsihal_read_reg_nk((((73 as i32)) as u32), ((ee) as u32), (((*((*(ctx)).evtr)).id) as u32))) as u64);
        { let __old = wp; let __nv = (__old | (((((*((*(ctx)).evtr)).ring).wp) & ((18446744069414584320 as u64))))); wp = __nv; __nv };
        ((*((*(ctx)).evtr)).ring).wp = wp;
        rp_local = ((*((*(ctx)).evtr)).ring).rp_local;
    } else {
        rp = ((gsihal_read_reg_nk((((66 as i32)) as u32), ((ee) as u32), ((((*(ctx)).props).ch_id) as u32))) as u64);
        { let __old = rp; let __nv = (__old | (((((*(ctx)).ring).rp) & ((18446744069414584320 as u64))))); rp = __nv; __nv };
        ((*(ctx)).ring).rp = rp;
        wp = ((gsihal_read_reg_nk((((68 as i32)) as u32), ((ee) as u32), ((((*(ctx)).props).ch_id) as u32))) as u64);
        { let __old = wp; let __nv = (__old | (((((*(ctx)).ring).wp) & ((18446744069414584320 as u64))))); wp = __nv; __nv };
        ((*(ctx)).ring).wp = wp;
        rp_local = ((*(ctx)).ring).rp_local;
    }
    if ((((*(ctx)).props).dir) == ((0 as u32))) {
        (*(is_empty)) = ((if ((rp_local) == (rp)) { (1 as i32) } else { (0 as i32) })) != 0;
    } else {
        (*(is_empty)) = ((if ((wp) == (rp)) { (1 as i32) } else { (0 as i32) })) != 0;
    }
    spin_unlock_irqrestore(slock, flags);
    if ((((((*(ctx)).props).dir) == ((0 as u32)))) && (!((*(ctx)).evtr).is_null())) {
        {  };
        if !(gsi_ctx).is_null() {
            {
                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d ch=%ld ev=%d RP=0x%llx WP=0x%llx RP_LOCAL=0x%llx\n\0".as_ptr()) as *const u8), ((b"gsi_is_channel_empty\0".as_ptr()) as *const u8), (4173 as i32), chan_hdl, (((*((*(ctx)).evtr)).id) as i32), rp, wp, rp_local);
                }
            }
            {
                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d ch=%ld ev=%d RP=0x%llx WP=0x%llx RP_LOCAL=0x%llx\n\0".as_ptr()) as *const u8), ((b"gsi_is_channel_empty\0".as_ptr()) as *const u8), (4173 as i32), chan_hdl, (((*((*(ctx)).evtr)).id) as i32), rp, wp, rp_local);
                }
            }
        }
    } else {
        {  };
        if !(gsi_ctx).is_null() {
            {
                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d ch=%lu RP=0x%llx WP=0x%llx RP_LOCAL=0x%llx\n\0".as_ptr()) as *const u8), ((b"gsi_is_channel_empty\0".as_ptr()) as *const u8), (4176 as i32), chan_hdl, rp, wp, rp_local);
                }
            }
            {
                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d ch=%lu RP=0x%llx WP=0x%llx RP_LOCAL=0x%llx\n\0".as_ptr()) as *const u8), ((b"gsi_is_channel_empty\0".as_ptr()) as *const u8), (4176 as i32), chan_hdl, rp, wp, rp_local);
                }
            }
        }
    }
    return (0 as i32);
}

// source line 4182
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsi_is_event_pending(mut chan_hdl: u64) -> bool {
    let mut ctx: *mut gsi_chan_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gsi_chan_ctx);
    let mut rp: u64 = 0 as u64;
    let mut rp_local: u64 = 0 as u64;
    let mut ee: i32 = 0 as i32;
    if ((chan_hdl) >= ((((*(gsi_ctx)).max_ch) as u64))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d bad params chan_hdl=%lu\n\0".as_ptr()) as *const u8), ((b"gsi_is_event_pending\0".as_ptr()) as *const u8), (4189 as i32), chan_hdl);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d bad params chan_hdl=%lu\n\0".as_ptr()) as *const u8), ((b"gsi_is_event_pending\0".as_ptr()) as *const u8), (4189 as i32), chan_hdl);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d bad params chan_hdl=%lu\n\0".as_ptr()) as *const u8), ((b"gsi_is_event_pending\0".as_ptr()) as *const u8), (4189 as i32), chan_hdl);
                    }
                }
            }
        }
        return ((0 as i32)) != 0;
    }
    ctx = (((((((&raw mut (*(gsi_ctx)).chan)) as *mut gsi_chan_ctx)).wrapping_offset((chan_hdl) as isize))) as *mut gsi_chan_ctx);
    ee = ((((*(gsi_ctx)).per).ee) as i32);
    rp = ((((*((*(ctx)).evtr)).props).gsi_read_event_ring_rp).unwrap_unchecked())((((&raw mut (*((*(ctx)).evtr)).props)) as *mut gsi_evt_ring_props), (*((*(ctx)).evtr)).id, ee);
    { let __old = rp; let __nv = (__old | (((((*((*(ctx)).evtr)).ring).rp) & ((18446744069414584320 as u64))))); rp = __nv; __nv };
    rp_local = ((*((*(ctx)).evtr)).ring).rp_local;
    return ((rp) != (rp_local));
}

// source line 4206
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __gsi_get_gci_cookie(mut ctx: *mut gsi_chan_ctx, mut idx: u16) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut end: i32 = 0 as i32;
    if (!(((*((*(ctx)).user_data).wrapping_offset((idx) as isize))).valid)) {
        ((*((*(ctx)).user_data).wrapping_offset((idx) as isize))).valid = ((1 as i32)) != 0;
        return ((idx) as i32);
    }
    { let __lp = ((&raw mut ((*(ctx)).stats).userdata_in_use)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    end = ((((((*(ctx)).ring).max_num_elem) as i32)).wrapping_add((1 as i32)));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((17 as i32)))) { break '__kf_loop_1; }
            if (!(((*((*(ctx)).user_data).wrapping_offset((((end).wrapping_add(i))) as isize))).valid)) {
                ((*((*(ctx)).user_data).wrapping_offset((((end).wrapping_add(i))) as isize))).valid = ((1 as i32)) != 0;
                return ((end).wrapping_add(i));
            }
        }
    }
    {
        {  };
        if !(gsi_ctx).is_null() {
            {
                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d escape buffer is full\n\0".as_ptr()) as *const u8), ((b"__gsi_get_gci_cookie\0".as_ptr()) as *const u8), (4231 as i32));
                }
            }
            {
                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d escape buffer is full\n\0".as_ptr()) as *const u8), ((b"__gsi_get_gci_cookie\0".as_ptr()) as *const u8), (4231 as i32));
                }
            }
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (end))) { break '__kf_loop_2; }
            if (!(((*((*(ctx)).user_data).wrapping_offset((i) as isize))).valid)) {
                ((*((*(ctx)).user_data).wrapping_offset((i) as isize))).valid = ((1 as i32)) != 0;
                return i;
            }
        }
    }
    {
        { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d both userdata array and escape buffer is full\n\0".as_ptr()) as *const u8), ((b"__gsi_get_gci_cookie\0".as_ptr()) as *const u8), (4240 as i32));
 };
        if !(gsi_ctx).is_null() {
            {
                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d both userdata array and escape buffer is full\n\0".as_ptr()) as *const u8), ((b"__gsi_get_gci_cookie\0".as_ptr()) as *const u8), (4240 as i32));
                }
            }
            {
                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d both userdata array and escape buffer is full\n\0".as_ptr()) as *const u8), ((b"__gsi_get_gci_cookie\0".as_ptr()) as *const u8), (4240 as i32));
                }
            }
        }
    }
    {
        __kabi_asm_gsim_gsi_42();
        {
            {
            }
            core::hint::unreachable_unchecked();
        }
    }
    return (65535 as i32);
}

// source line 4245
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __gsi_populate_gci_tre(mut ctx: *mut gsi_chan_ctx, mut xfer: *mut gsi_xfer_elem) -> i32 {
    let mut gci_tre: gsi_gci_tre = core::mem::zeroed::<gsi_gci_tre>();
    let mut tre_gci_ptr: *mut gsi_gci_tre = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gsi_gci_tre);
    let mut idx: u16 = 0 as u16;
    memset((((((&raw mut (gci_tre))) as *mut gsi_gci_tre)) as *mut core::ffi::c_void), (0 as i32), (16u64));
    if ((((*(xfer)).addr) & ((18446742974197923840 as u64)))) != 0 {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d chan_hdl=%u add too large=%llx\n\0".as_ptr()) as *const u8), ((b"__gsi_populate_gci_tre\0".as_ptr()) as *const u8), (4255 as i32), ((((*(ctx)).props).ch_id) as i32), (*(xfer)).addr);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d chan_hdl=%u add too large=%llx\n\0".as_ptr()) as *const u8), ((b"__gsi_populate_gci_tre\0".as_ptr()) as *const u8), (4255 as i32), ((((*(ctx)).props).ch_id) as i32), (*(xfer)).addr);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d chan_hdl=%u add too large=%llx\n\0".as_ptr()) as *const u8), ((b"__gsi_populate_gci_tre\0".as_ptr()) as *const u8), (4255 as i32), ((((*(ctx)).props).ch_id) as i32), (*(xfer)).addr);
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(xfer)).r#type) != ((0 as u32))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d chan_hdl=%u bad RE type=%u\n\0".as_ptr()) as *const u8), ((b"__gsi_populate_gci_tre\0".as_ptr()) as *const u8), (4261 as i32), ((((*(ctx)).props).ch_id) as i32), (*(xfer)).r#type);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d chan_hdl=%u bad RE type=%u\n\0".as_ptr()) as *const u8), ((b"__gsi_populate_gci_tre\0".as_ptr()) as *const u8), (4261 as i32), ((((*(ctx)).props).ch_id) as i32), (*(xfer)).r#type);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d chan_hdl=%u bad RE type=%u\n\0".as_ptr()) as *const u8), ((b"__gsi_populate_gci_tre\0".as_ptr()) as *const u8), (4261 as i32), ((((*(ctx)).props).ch_id) as i32), (*(xfer)).r#type);
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    idx = gsi_find_idx_from_addr((((&raw mut (*(ctx)).ring)) as *mut gsi_ring_ctx), ((*(ctx)).ring).wp_local);
    tre_gci_ptr = ((((((*(ctx)).ring).base_va).wrapping_add(((((((idx) as i32)).wrapping_mul(((((*(ctx)).ring).elem_sz) as i32)))) as u64)))) as *mut gsi_gci_tre);
    gsi_gci_tre::__bf_set_buffer_ptr((((&raw mut (gci_tre))) as *mut gsi_gci_tre), (*(xfer)).addr);
    gsi_gci_tre::__bf_set_buf_len((((&raw mut (gci_tre))) as *mut gsi_gci_tre), (((*(xfer)).len) as u64));
    gsi_gci_tre::__bf_set_re_type((((&raw mut (gci_tre))) as *mut gsi_gci_tre), (((8 as i32)) as u64));
    gsi_gci_tre::__bf_set_cookie((((&raw mut (gci_tre))) as *mut gsi_gci_tre), ((__gsi_get_gci_cookie(ctx, idx)) as u64));
    if ((gsi_gci_tre::__bf_get_cookie((((&raw mut (gci_tre))) as *const gsi_gci_tre))) > (((((((((*(ctx)).ring).max_num_elem) as i32)).wrapping_add((17 as i32)))) as u64))) {
        return ((1 as i32)).wrapping_neg();
    }
    (*(tre_gci_ptr)) = gci_tre;
    ((*((*(ctx)).user_data).wrapping_offset((gsi_gci_tre::__bf_get_cookie((((&raw mut (gci_tre))) as *const gsi_gci_tre))) as isize))).p = (*(xfer)).xfer_user_data;
    return (0 as i32);
}

// source line 4283
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __gsi_populate_tre(mut ctx: *mut gsi_chan_ctx, mut xfer: *mut gsi_xfer_elem) -> i32 {
    let mut tre: gsi_tre = core::mem::zeroed::<gsi_tre>();
    let mut tre_ptr: *mut gsi_tre = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gsi_tre);
    let mut idx: u16 = 0 as u16;
    memset((((((&raw mut (tre))) as *mut gsi_tre)) as *mut core::ffi::c_void), (0 as i32), (16u64));
    core::ptr::write_unaligned(((&raw mut (tre).buffer_ptr)) as *mut u64, (*(xfer)).addr);
    core::ptr::write_unaligned(((&raw mut (tre).buf_len)) as *mut u16, (*(xfer)).len);
    if (((*(xfer)).r#type) == ((0 as u32))) {
        core::ptr::write_unaligned(((&raw mut (tre).re_type)) as *mut u8, (((2 as i32)) as u8));
    } else {
        if (((*(xfer)).r#type) == ((((1 as i32)) as u32))) {
            core::ptr::write_unaligned(((&raw mut (tre).re_type)) as *mut u8, (((3 as i32)) as u8));
        } else {
            if (((*(xfer)).r#type) == ((((2 as i32)) as u32))) {
                core::ptr::write_unaligned(((&raw mut (tre).re_type)) as *mut u8, (((4 as i32)) as u8));
            } else {
                {
                    { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d chan_hdl=%u bad RE type=%u\n\0".as_ptr()) as *const u8), ((b"__gsi_populate_tre\0".as_ptr()) as *const u8), (4301 as i32), ((((*(ctx)).props).ch_id) as i32), (*(xfer)).r#type);
 };
                    if !(gsi_ctx).is_null() {
                        {
                            if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                                ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d chan_hdl=%u bad RE type=%u\n\0".as_ptr()) as *const u8), ((b"__gsi_populate_tre\0".as_ptr()) as *const u8), (4301 as i32), ((((*(ctx)).props).ch_id) as i32), (*(xfer)).r#type);
                            }
                        }
                        {
                            if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                                ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d chan_hdl=%u bad RE type=%u\n\0".as_ptr()) as *const u8), ((b"__gsi_populate_tre\0".as_ptr()) as *const u8), (4301 as i32), ((((*(ctx)).props).ch_id) as i32), (*(xfer)).r#type);
                            }
                        }
                    }
                }
                return ((22 as i32)).wrapping_neg();
            }
        }
    }
    gsi_tre::__bf_set_bei((((&raw mut (tre))) as *mut gsi_tre), (((if ((((((*(xfer)).flags) as i32)) & ((1024 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) as u16));
    gsi_tre::__bf_set_ieot((((&raw mut (tre))) as *mut gsi_tre), (((if ((((((*(xfer)).flags) as i32)) & ((512 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) as u16));
    gsi_tre::__bf_set_ieob((((&raw mut (tre))) as *mut gsi_tre), (((if ((((((*(xfer)).flags) as i32)) & ((256 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) as u16));
    gsi_tre::__bf_set_chain((((&raw mut (tre))) as *mut gsi_tre), (((if ((((((*(xfer)).flags) as i32)) & ((1 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) as u16));
    if core::hint::unlikely((((*(ctx)).state) == ((0 as u32)))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d bad state %d\n\0".as_ptr()) as *const u8), ((b"__gsi_populate_tre\0".as_ptr()) as *const u8), (4311 as i32), (*(ctx)).state);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d bad state %d\n\0".as_ptr()) as *const u8), ((b"__gsi_populate_tre\0".as_ptr()) as *const u8), (4311 as i32), (*(ctx)).state);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d bad state %d\n\0".as_ptr()) as *const u8), ((b"__gsi_populate_tre\0".as_ptr()) as *const u8), (4311 as i32), (*(ctx)).state);
                    }
                }
            }
        }
        return ((7 as i32)).wrapping_neg();
    }
    idx = gsi_find_idx_from_addr((((&raw mut (*(ctx)).ring)) as *mut gsi_ring_ctx), ((*(ctx)).ring).wp_local);
    tre_ptr = ((((((*(ctx)).ring).base_va).wrapping_add(((((((idx) as i32)).wrapping_mul(((((*(ctx)).ring).elem_sz) as i32)))) as u64)))) as *mut gsi_tre);
    (*(tre_ptr)) = tre;
    ((*((*(ctx)).user_data).wrapping_offset((idx) as isize))).valid = ((1 as i32)) != 0;
    ((*((*(ctx)).user_data).wrapping_offset((idx) as isize))).p = (*(xfer)).xfer_user_data;
    return (0 as i32);
}

// source line 4327
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsi_queue_xfer(mut chan_hdl: u64, mut num_xfers: u16, mut xfer: *mut gsi_xfer_elem, mut ring_db: bool) -> i32 {
    let mut ctx: *mut gsi_chan_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gsi_chan_ctx);
    let mut free: u16 = 0 as u16;
    let mut wp_rollback: u64 = 0 as u64;
    let mut i: i32 = 0 as i32;
    let mut slock: *mut spinlock = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spinlock);
    let mut flags: u64 = 0 as u64;
    static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
    '__lbl_ring_doorbell: {
        if (!(!(gsi_ctx).is_null())) {
            { {
}
_printk(((b"\x013%s:%d gsi context not allocated\n\0".as_ptr()) as *const u8), ((b"gsi_queue_xfer\0".as_ptr()) as *const u8), (4338 as i32)) };
            return ((8 as i32)).wrapping_neg();
        }
        if ((((chan_hdl) >= ((((*(gsi_ctx)).max_ch) as u64)))) || ((((((num_xfers) as i32)) != 0) && ((!(!(xfer).is_null())))))) {
            {
                { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d bad params chan_hdl=%lu num_xfers=%u xfer=%pK\n\0".as_ptr()) as *const u8), ((b"gsi_queue_xfer\0".as_ptr()) as *const u8), (4344 as i32), chan_hdl, ((num_xfers) as i32), xfer);
 };
                if !(gsi_ctx).is_null() {
                    {
                        if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d bad params chan_hdl=%lu num_xfers=%u xfer=%pK\n\0".as_ptr()) as *const u8), ((b"gsi_queue_xfer\0".as_ptr()) as *const u8), (4344 as i32), chan_hdl, ((num_xfers) as i32), xfer);
                        }
                    }
                    {
                        if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d bad params chan_hdl=%lu num_xfers=%u xfer=%pK\n\0".as_ptr()) as *const u8), ((b"gsi_queue_xfer\0".as_ptr()) as *const u8), (4344 as i32), chan_hdl, ((num_xfers) as i32), xfer);
                        }
                    }
                }
            }
            return ((6 as i32)).wrapping_neg();
        }
        if core::hint::unlikely(((((*((((&raw mut (*(gsi_ctx)).chan)) as *mut gsi_chan_ctx)).wrapping_offset((chan_hdl) as isize))).state) == ((0 as u32)))) {
            {
                { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d bad state %d\n\0".as_ptr()) as *const u8), ((b"gsi_queue_xfer\0".as_ptr()) as *const u8), (4351 as i32), ((*((((&raw mut (*(gsi_ctx)).chan)) as *mut gsi_chan_ctx)).wrapping_offset((chan_hdl) as isize))).state);
 };
                if !(gsi_ctx).is_null() {
                    {
                        if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d bad state %d\n\0".as_ptr()) as *const u8), ((b"gsi_queue_xfer\0".as_ptr()) as *const u8), (4351 as i32), ((*((((&raw mut (*(gsi_ctx)).chan)) as *mut gsi_chan_ctx)).wrapping_offset((chan_hdl) as isize))).state);
                        }
                    }
                    {
                        if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d bad state %d\n\0".as_ptr()) as *const u8), ((b"gsi_queue_xfer\0".as_ptr()) as *const u8), (4351 as i32), ((*((((&raw mut (*(gsi_ctx)).chan)) as *mut gsi_chan_ctx)).wrapping_offset((chan_hdl) as isize))).state);
                        }
                    }
                }
            }
            return ((7 as i32)).wrapping_neg();
        }
        ctx = (((((((&raw mut (*(gsi_ctx)).chan)) as *mut gsi_chan_ctx)).wrapping_offset((chan_hdl) as isize))) as *mut gsi_chan_ctx);
        if ((((((*(ctx)).props).prot) != ((((2 as i32)) as u32)))) && (((((*(ctx)).props).prot) != ((((5 as i32)) as u32))))) {
            {
                { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d op not supported for protocol %u\n\0".as_ptr()) as *const u8), ((b"gsi_queue_xfer\0".as_ptr()) as *const u8), (4360 as i32), ((*(ctx)).props).prot);
 };
                if !(gsi_ctx).is_null() {
                    {
                        if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d op not supported for protocol %u\n\0".as_ptr()) as *const u8), ((b"gsi_queue_xfer\0".as_ptr()) as *const u8), (4360 as i32), ((*(ctx)).props).prot);
                        }
                    }
                    {
                        if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d op not supported for protocol %u\n\0".as_ptr()) as *const u8), ((b"gsi_queue_xfer\0".as_ptr()) as *const u8), (4360 as i32), ((*(ctx)).props).prot);
                        }
                    }
                }
            }
            return ((7 as i32)).wrapping_neg();
        }
        if !((*(ctx)).evtr).is_null() {
            slock = (((&raw mut ((*((*(ctx)).evtr)).ring).slock)) as *mut spinlock);
        } else {
            slock = (((&raw mut ((*(ctx)).ring).slock)) as *mut spinlock);
        }
        {
            {
                (1 as i32);
                flags = _raw_spin_lock_irqsave(spinlock_check(slock));
            }
            {
            }
            {
            }
        }
        if (!((num_xfers) != 0)) {
            break '__lbl_ring_doorbell;
        }
        if ((((*(ctx)).props).prot) != ((((5 as i32)) as u32))) {
            __gsi_query_channel_free_re(ctx, (((&raw mut (free))) as *mut u16));
            if ((((num_xfers) as i32)) > (((free) as i32))) {
                {
                    {
                        if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"gsi_queue_xfer\0".as_ptr()) as *const u8))) != 0 {
                            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d chan_hdl=%lu num_xfers=%u free=%u\n\0".as_ptr()) as *const u8), ((b"gsi_queue_xfer\0".as_ptr()) as *const u8), (4383 as i32), chan_hdl, ((num_xfers) as i32), ((free) as i32));
 };
                        }
                    }
                    if !(gsi_ctx).is_null() {
                        {
                            if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                                ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d chan_hdl=%lu num_xfers=%u free=%u\n\0".as_ptr()) as *const u8), ((b"gsi_queue_xfer\0".as_ptr()) as *const u8), (4383 as i32), chan_hdl, ((num_xfers) as i32), ((free) as i32));
                            }
                        }
                        {
                            if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                                ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d chan_hdl=%lu num_xfers=%u free=%u\n\0".as_ptr()) as *const u8), ((b"gsi_queue_xfer\0".as_ptr()) as *const u8), (4383 as i32), chan_hdl, ((num_xfers) as i32), ((free) as i32));
                            }
                        }
                    }
                }
                spin_unlock_irqrestore(slock, flags);
                return ((2 as i32)).wrapping_neg();
            }
        }
        wp_rollback = ((*(ctx)).ring).wp_local;
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (((num_xfers) as i32)))) { break '__kf_loop_1; }
                if ((((*(ctx)).props).prot) == ((((5 as i32)) as u32))) {
                    if (__gsi_populate_gci_tre(ctx, ((((xfer).wrapping_offset((i) as isize))) as *mut gsi_xfer_elem))) != 0 {
                        break '__kf_loop_1;
                    }
                } else {
                    if (__gsi_populate_tre(ctx, ((((xfer).wrapping_offset((i) as isize))) as *mut gsi_xfer_elem))) != 0 {
                        break '__kf_loop_1;
                    }
                }
                gsi_incr_ring_wp((((&raw mut (*(ctx)).ring)) as *mut gsi_ring_ctx));
            }
        }
        if ((i) != (((num_xfers) as i32))) {
            ((*(ctx)).ring).wp_local = wp_rollback;
            spin_unlock_irqrestore(slock, flags);
            return ((6 as i32)).wrapping_neg();
        }
        { let __lp = ((&raw mut ((*(ctx)).stats).queued)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((num_xfers) as u64)); *__lp = __nv; __nv };
    } // label: ring_doorbell
    if ring_db {
        {
            {
            }
            core::arch::asm!("dsb st", options(nostack));
        }
        gsi_ring_chan_doorbell(ctx);
    }
    spin_unlock_irqrestore(slock, flags);
    return (0 as i32);
    0 as i32
}

// source line 4423
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsi_start_xfer(mut chan_hdl: u64) -> i32 {
    let mut ctx: *mut gsi_chan_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gsi_chan_ctx);
    if (!(!(gsi_ctx).is_null())) {
        { {
}
_printk(((b"\x013%s:%d gsi context not allocated\n\0".as_ptr()) as *const u8), ((b"gsi_start_xfer\0".as_ptr()) as *const u8), (4428 as i32)) };
        return ((8 as i32)).wrapping_neg();
    }
    if ((chan_hdl) >= ((((*(gsi_ctx)).max_ch) as u64))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d bad params chan_hdl=%lu\n\0".as_ptr()) as *const u8), ((b"gsi_start_xfer\0".as_ptr()) as *const u8), (4433 as i32), chan_hdl);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d bad params chan_hdl=%lu\n\0".as_ptr()) as *const u8), ((b"gsi_start_xfer\0".as_ptr()) as *const u8), (4433 as i32), chan_hdl);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d bad params chan_hdl=%lu\n\0".as_ptr()) as *const u8), ((b"gsi_start_xfer\0".as_ptr()) as *const u8), (4433 as i32), chan_hdl);
                    }
                }
            }
        }
        return ((6 as i32)).wrapping_neg();
    }
    ctx = (((((((&raw mut (*(gsi_ctx)).chan)) as *mut gsi_chan_ctx)).wrapping_offset((chan_hdl) as isize))) as *mut gsi_chan_ctx);
    if ((((((*(ctx)).props).prot) != ((((2 as i32)) as u32)))) && (((((*(ctx)).props).prot) != ((((5 as i32)) as u32))))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d op not supported for protocol %u\n\0".as_ptr()) as *const u8), ((b"gsi_start_xfer\0".as_ptr()) as *const u8), (4441 as i32), ((*(ctx)).props).prot);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d op not supported for protocol %u\n\0".as_ptr()) as *const u8), ((b"gsi_start_xfer\0".as_ptr()) as *const u8), (4441 as i32), ((*(ctx)).props).prot);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d op not supported for protocol %u\n\0".as_ptr()) as *const u8), ((b"gsi_start_xfer\0".as_ptr()) as *const u8), (4441 as i32), ((*(ctx)).props).prot);
                    }
                }
            }
        }
        return ((7 as i32)).wrapping_neg();
    }
    if (((*(ctx)).state) == ((0 as u32))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d bad state %d\n\0".as_ptr()) as *const u8), ((b"gsi_start_xfer\0".as_ptr()) as *const u8), (4446 as i32), (*(ctx)).state);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d bad state %d\n\0".as_ptr()) as *const u8), ((b"gsi_start_xfer\0".as_ptr()) as *const u8), (4446 as i32), (*(ctx)).state);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d bad state %d\n\0".as_ptr()) as *const u8), ((b"gsi_start_xfer\0".as_ptr()) as *const u8), (4446 as i32), (*(ctx)).state);
                    }
                }
            }
        }
        return ((7 as i32)).wrapping_neg();
    }
    if ((((*(ctx)).ring).wp) == (((*(ctx)).ring).wp_local)) {
        return (0 as i32);
    }
    gsi_ring_chan_doorbell(ctx);
    return (0 as i32);
}

// source line 4459
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsi_poll_channel(mut chan_hdl: u64, mut notify: *mut gsi_chan_xfer_notify) -> i32 {
    let mut unused_var: i32 = 0 as i32;
    return gsi_poll_n_channel(chan_hdl, notify, (1 as i32), (((&raw mut (unused_var))) as *mut i32));
}

// source line 4468
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsi_poll_n_channel(mut chan_hdl: u64, mut notify: *mut gsi_chan_xfer_notify, mut expected_num: i32, mut actual_num: *mut i32) -> i32 {
    let mut ctx: *mut gsi_chan_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gsi_chan_ctx);
    let mut rp: u64 = 0 as u64;
    let mut ee: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut flags: u64 = 0 as u64;
    if (!(!(gsi_ctx).is_null())) {
        { {
}
_printk(((b"\x013%s:%d gsi context not allocated\n\0".as_ptr()) as *const u8), ((b"gsi_poll_n_channel\0".as_ptr()) as *const u8), (4479 as i32)) };
        return ((8 as i32)).wrapping_neg();
    }
    if ((((((((chan_hdl) >= ((((*(gsi_ctx)).max_ch) as u64)))) || ((!(!(notify).is_null()))))) || ((!(!(actual_num).is_null()))))) || (((expected_num) <= ((0 as i32))))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d bad params chan_hdl=%lu notify=%pK\n\0".as_ptr()) as *const u8), ((b"gsi_poll_n_channel\0".as_ptr()) as *const u8), (4486 as i32), chan_hdl, notify);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d bad params chan_hdl=%lu notify=%pK\n\0".as_ptr()) as *const u8), ((b"gsi_poll_n_channel\0".as_ptr()) as *const u8), (4486 as i32), chan_hdl, notify);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d bad params chan_hdl=%lu notify=%pK\n\0".as_ptr()) as *const u8), ((b"gsi_poll_n_channel\0".as_ptr()) as *const u8), (4486 as i32), chan_hdl, notify);
                    }
                }
            }
        }
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d actual_num=%pK expected_num=%d\n\0".as_ptr()) as *const u8), ((b"gsi_poll_n_channel\0".as_ptr()) as *const u8), (4488 as i32), actual_num, expected_num);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d actual_num=%pK expected_num=%d\n\0".as_ptr()) as *const u8), ((b"gsi_poll_n_channel\0".as_ptr()) as *const u8), (4488 as i32), actual_num, expected_num);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d actual_num=%pK expected_num=%d\n\0".as_ptr()) as *const u8), ((b"gsi_poll_n_channel\0".as_ptr()) as *const u8), (4488 as i32), actual_num, expected_num);
                    }
                }
            }
        }
        return ((6 as i32)).wrapping_neg();
    }
    ctx = (((((((&raw mut (*(gsi_ctx)).chan)) as *mut gsi_chan_ctx)).wrapping_offset((chan_hdl) as isize))) as *mut gsi_chan_ctx);
    ee = ((((*(gsi_ctx)).per).ee) as i32);
    if ((((((*(ctx)).props).prot) != ((((2 as i32)) as u32)))) && (((((*(ctx)).props).prot) != ((((5 as i32)) as u32))))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d op not supported for protocol %u\n\0".as_ptr()) as *const u8), ((b"gsi_poll_n_channel\0".as_ptr()) as *const u8), (4497 as i32), ((*(ctx)).props).prot);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d op not supported for protocol %u\n\0".as_ptr()) as *const u8), ((b"gsi_poll_n_channel\0".as_ptr()) as *const u8), (4497 as i32), ((*(ctx)).props).prot);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d op not supported for protocol %u\n\0".as_ptr()) as *const u8), ((b"gsi_poll_n_channel\0".as_ptr()) as *const u8), (4497 as i32), ((*(ctx)).props).prot);
                    }
                }
            }
        }
        return ((7 as i32)).wrapping_neg();
    }
    if core::hint::unlikely((((*(ctx)).state) == ((0 as u32)))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d bad state %d\n\0".as_ptr()) as *const u8), ((b"gsi_poll_n_channel\0".as_ptr()) as *const u8), (4503 as i32), (*(ctx)).state);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d bad state %d\n\0".as_ptr()) as *const u8), ((b"gsi_poll_n_channel\0".as_ptr()) as *const u8), (4503 as i32), (*(ctx)).state);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d bad state %d\n\0".as_ptr()) as *const u8), ((b"gsi_poll_n_channel\0".as_ptr()) as *const u8), (4503 as i32), (*(ctx)).state);
                    }
                }
            }
        }
        return ((7 as i32)).wrapping_neg();
    }
    if (!(!((*(ctx)).evtr).is_null())) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d no event ring associated chan_hdl=%lu\n\0".as_ptr()) as *const u8), ((b"gsi_poll_n_channel\0".as_ptr()) as *const u8), (4508 as i32), chan_hdl);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d no event ring associated chan_hdl=%lu\n\0".as_ptr()) as *const u8), ((b"gsi_poll_n_channel\0".as_ptr()) as *const u8), (4508 as i32), chan_hdl);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d no event ring associated chan_hdl=%lu\n\0".as_ptr()) as *const u8), ((b"gsi_poll_n_channel\0".as_ptr()) as *const u8), (4508 as i32), chan_hdl);
                    }
                }
            }
        }
        return ((7 as i32)).wrapping_neg();
    }
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut ((*((*(ctx)).evtr)).ring).slock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    if ((((*((*(ctx)).evtr)).ring).rp) == (((*((*(ctx)).evtr)).ring).rp_local)) {
        rp = ((((*((*(ctx)).evtr)).props).gsi_read_event_ring_rp).unwrap_unchecked())((((&raw mut (*((*(ctx)).evtr)).props)) as *mut gsi_evt_ring_props), (*((*(ctx)).evtr)).id, ee);
        { let __old = rp; let __nv = (__old | (((((*((*(ctx)).evtr)).ring).rp) & ((18446744069414584320 as u64))))); rp = __nv; __nv };
        ((*((*(ctx)).evtr)).ring).rp = rp;
        if ((rp) == (((*((*(ctx)).evtr)).ring).rp_local)) {
            if ((((*(gsi_ctx)).per).ver) >= ((((10 as i32)) as u32))) {
                gsihal_write_reg_nk((((133 as i32)) as u32), ((ee) as u32), gsihal_get_ch_reg_idx((((*((*(ctx)).evtr)).id) as u32)), gsihal_get_ch_reg_mask((((*((*(ctx)).evtr)).id) as u32)));
            } else {
                gsihal_write_reg_n((((20 as i32)) as u32), ((ee) as u32), (((((1 as i32)) << (((((*((*(ctx)).evtr)).id) as i32)) as u32))) as u32));
            }
            {
                {
                }
                core::arch::asm!("dmb oshst", options(nostack));
            }
            rp = ((((*((*(ctx)).evtr)).props).gsi_read_event_ring_rp).unwrap_unchecked())((((&raw mut (*((*(ctx)).evtr)).props)) as *mut gsi_evt_ring_props), (*((*(ctx)).evtr)).id, ee);
            { let __old = rp; let __nv = (__old | (((((*((*(ctx)).evtr)).ring).rp) & ((18446744069414584320 as u64))))); rp = __nv; __nv };
            ((*((*(ctx)).evtr)).ring).rp = rp;
            if ((rp) == (((*((*(ctx)).evtr)).ring).rp_local)) {
                spin_unlock_irqrestore((((&raw mut ((*((*(ctx)).evtr)).ring).slock)) as *mut spinlock), flags);
                { let __lp = ((&raw mut ((*(ctx)).stats).poll_empty)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                return (9 as i32);
            }
        }
    }
    (*(actual_num)) = ((gsi_get_complete_num((((&raw mut (*((*(ctx)).evtr)).ring)) as *mut gsi_ring_ctx), ((*((*(ctx)).evtr)).ring).rp_local, ((*((*(ctx)).evtr)).ring).rp)) as i32);
    if (((*(actual_num))) > (expected_num)) {
        (*(actual_num)) = expected_num;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(actual_num))))) { break '__kf_loop_1; }
            gsi_process_evt_re((*(ctx)).evtr, (notify).wrapping_offset((i) as isize), ((0 as i32)) != 0);
        }
    }
    spin_unlock_irqrestore((((&raw mut ((*((*(ctx)).evtr)).ring).slock)) as *mut spinlock), flags);
    { let __lp = ((&raw mut ((*(ctx)).stats).poll_ok)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    return (0 as i32);
}

// source line 4564
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsi_config_channel_mode(mut chan_hdl: u64, mut mode: u32) -> i32 {
    let mut ctx: *mut gsi_chan_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gsi_chan_ctx);
    let mut coal_ctx: *mut gsi_chan_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gsi_chan_ctx);
    let mut curr: u32 = 0 as u32;
    let mut flags: u64 = 0 as u64;
    let mut chan_mode: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    if (!(!(gsi_ctx).is_null())) {
        { {
}
_printk(((b"\x013%s:%d gsi context not allocated\n\0".as_ptr()) as *const u8), ((b"gsi_config_channel_mode\0".as_ptr()) as *const u8), (4573 as i32)) };
        return ((8 as i32)).wrapping_neg();
    }
    if ((chan_hdl) >= ((((*(gsi_ctx)).max_ch) as u64))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d bad params chan_hdl=%lu mode=%u\n\0".as_ptr()) as *const u8), ((b"gsi_config_channel_mode\0".as_ptr()) as *const u8), (4578 as i32), chan_hdl, mode);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d bad params chan_hdl=%lu mode=%u\n\0".as_ptr()) as *const u8), ((b"gsi_config_channel_mode\0".as_ptr()) as *const u8), (4578 as i32), chan_hdl, mode);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d bad params chan_hdl=%lu mode=%u\n\0".as_ptr()) as *const u8), ((b"gsi_config_channel_mode\0".as_ptr()) as *const u8), (4578 as i32), chan_hdl, mode);
                    }
                }
            }
        }
        return ((6 as i32)).wrapping_neg();
    }
    ctx = (((((((&raw mut (*(gsi_ctx)).chan)) as *mut gsi_chan_ctx)).wrapping_offset((chan_hdl) as isize))) as *mut gsi_chan_ctx);
    if ((((((*(ctx)).props).prot) != ((((2 as i32)) as u32)))) && (((((*(ctx)).props).prot) != ((((5 as i32)) as u32))))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d op not supported for protocol %u\n\0".as_ptr()) as *const u8), ((b"gsi_config_channel_mode\0".as_ptr()) as *const u8), (4586 as i32), ((*(ctx)).props).prot);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d op not supported for protocol %u\n\0".as_ptr()) as *const u8), ((b"gsi_config_channel_mode\0".as_ptr()) as *const u8), (4586 as i32), ((*(ctx)).props).prot);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d op not supported for protocol %u\n\0".as_ptr()) as *const u8), ((b"gsi_config_channel_mode\0".as_ptr()) as *const u8), (4586 as i32), ((*(ctx)).props).prot);
                    }
                }
            }
        }
        return ((7 as i32)).wrapping_neg();
    }
    if (!(!((*(ctx)).evtr).is_null())) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d cannot configure mode on chan_hdl=%lu\n\0".as_ptr()) as *const u8), ((b"gsi_config_channel_mode\0".as_ptr()) as *const u8), (4592 as i32), chan_hdl);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d cannot configure mode on chan_hdl=%lu\n\0".as_ptr()) as *const u8), ((b"gsi_config_channel_mode\0".as_ptr()) as *const u8), (4592 as i32), chan_hdl);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d cannot configure mode on chan_hdl=%lu\n\0".as_ptr()) as *const u8), ((b"gsi_config_channel_mode\0".as_ptr()) as *const u8), (4592 as i32), chan_hdl);
                    }
                }
            }
        }
        return ((7 as i32)).wrapping_neg();
    }
    if (atomic_read((((((&raw mut (*(ctx)).poll_mode)) as *mut atomic_t)) as *const atomic_t))) != 0 {
        curr = (((1 as i32)) as u32);
    } else {
        curr = (0 as u32);
    }
    if ((mode) == (curr)) {
        {
            {  };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d already in requested mode %u chan_hdl=%lu\n\0".as_ptr()) as *const u8), ((b"gsi_config_channel_mode\0".as_ptr()) as *const u8), (4603 as i32), curr, chan_hdl);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d already in requested mode %u chan_hdl=%lu\n\0".as_ptr()) as *const u8), ((b"gsi_config_channel_mode\0".as_ptr()) as *const u8), (4603 as i32), curr, chan_hdl);
                    }
                }
            }
        }
        return ((7 as i32)).wrapping_neg();
    }
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(gsi_ctx)).slock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    if ((((curr) == ((0 as u32)))) && (((mode) == ((((1 as i32)) as u32))))) {
        if ((((*(gsi_ctx)).per).ver) >= ((((10 as i32)) as u32))) {
            if ((((*((*(ctx)).evtr)).props).intr) != ((0 as u32))) {
                __gsi_config_ieob_irq_k(((((*(gsi_ctx)).per).ee) as i32), gsihal_get_ch_reg_idx((((*((*(ctx)).evtr)).id) as u32)), gsihal_get_ch_reg_mask((((*((*(ctx)).evtr)).id) as u32)), (0 as u32));
            }
        } else {
            __gsi_config_ieob_irq(((((*(gsi_ctx)).per).ee) as i32), (((((1 as i32)) << (((((*((*(ctx)).evtr)).id) as i32)) as u32))) as u32), (0 as u32));
        }
        if ((((*(gsi_ctx)).per).ver) >= ((((10 as i32)) as u32))) {
            gsihal_write_reg_nk((((133 as i32)) as u32), ((*(gsi_ctx)).per).ee, gsihal_get_ch_reg_idx((((*((*(ctx)).evtr)).id) as u32)), gsihal_get_ch_reg_mask((((*((*(ctx)).evtr)).id) as u32)));
        } else {
            gsihal_write_reg_n((((20 as i32)) as u32), ((*(gsi_ctx)).per).ee, (((((1 as i32)) << (((((*((*(ctx)).evtr)).id) as i32)) as u32))) as u32));
        }
        atomic_set((((&raw mut (*(ctx)).poll_mode)) as *mut atomic_t), ((mode) as i32));
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((*((*(ctx)).evtr)).num_of_chan_allocated) as i32)))) { break '__kf_loop_1; }
                atomic_set((((&raw mut (*((*((((&raw mut (*((*(ctx)).evtr)).chan)) as *mut *mut gsi_chan_ctx)).wrapping_offset((i) as isize)))).poll_mode)) as *mut atomic_t), ((mode) as i32));
            }
        }
        if ((((((*(ctx)).props).prot) == ((((5 as i32)) as u32)))) && (!((*((((&raw mut (*((*(ctx)).evtr)).chan)) as *mut *mut gsi_chan_ctx)))).is_null())) {
            atomic_set((((&raw mut (*((*((((&raw mut (*((*(ctx)).evtr)).chan)) as *mut *mut gsi_chan_ctx)).wrapping_offset(((0 as i32)) as isize)))).poll_mode)) as *mut atomic_t), ((mode) as i32));
        } else {
            if ((((((*(gsi_ctx)).coal_info).evchid) as i32)) == ((((*((*(ctx)).evtr)).id) as i32))) {
                coal_ctx = (((((((&raw mut (*(gsi_ctx)).chan)) as *mut gsi_chan_ctx)).wrapping_offset((((*(gsi_ctx)).coal_info).ch_id) as isize))) as *mut gsi_chan_ctx);
                if ((coal_ctx) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut gsi_chan_ctx))) {
                    atomic_set((((&raw mut (*(coal_ctx)).poll_mode)) as *mut atomic_t), ((mode) as i32));
                }
            }
        }
        {
            {  };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d set gsi_ctx evtr_id %d to %d mode\n\0".as_ptr()) as *const u8), ((b"gsi_config_channel_mode\0".as_ptr()) as *const u8), (4642 as i32), (((*((*(ctx)).evtr)).id) as i32), mode);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d set gsi_ctx evtr_id %d to %d mode\n\0".as_ptr()) as *const u8), ((b"gsi_config_channel_mode\0".as_ptr()) as *const u8), (4642 as i32), (((*((*(ctx)).evtr)).id) as i32), mode);
                    }
                }
            }
        }
        { let __lp = ((&raw mut ((*(ctx)).stats).callback_to_poll)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
    if ((((curr) == ((((1 as i32)) as u32)))) && (((mode) == ((0 as u32))))) {
        atomic_set((((&raw mut (*(ctx)).poll_mode)) as *mut atomic_t), ((mode) as i32));
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((*((*(ctx)).evtr)).num_of_chan_allocated) as i32)))) { break '__kf_loop_2; }
                atomic_set((((&raw mut (*((*((((&raw mut (*((*(ctx)).evtr)).chan)) as *mut *mut gsi_chan_ctx)).wrapping_offset((i) as isize)))).poll_mode)) as *mut atomic_t), ((mode) as i32));
            }
        }
        if ((((((*(ctx)).props).prot) == ((((5 as i32)) as u32)))) && (!((*((((&raw mut (*((*(ctx)).evtr)).chan)) as *mut *mut gsi_chan_ctx)))).is_null())) {
            atomic_set((((&raw mut (*((*((((&raw mut (*((*(ctx)).evtr)).chan)) as *mut *mut gsi_chan_ctx)).wrapping_offset(((0 as i32)) as isize)))).poll_mode)) as *mut atomic_t), ((mode) as i32));
        } else {
            if ((((((*(gsi_ctx)).coal_info).evchid) as i32)) == ((((*((*(ctx)).evtr)).id) as i32))) {
                coal_ctx = (((((((&raw mut (*(gsi_ctx)).chan)) as *mut gsi_chan_ctx)).wrapping_offset((((*(gsi_ctx)).coal_info).ch_id) as isize))) as *mut gsi_chan_ctx);
                if ((coal_ctx) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut gsi_chan_ctx))) {
                    atomic_set((((&raw mut (*(coal_ctx)).poll_mode)) as *mut atomic_t), ((mode) as i32));
                }
            }
        }
        if ((((*(gsi_ctx)).per).ver) >= ((((10 as i32)) as u32))) {
            if ((((*((*(ctx)).evtr)).props).intr) != ((0 as u32))) {
                __gsi_config_ieob_irq_k(((((*(gsi_ctx)).per).ee) as i32), gsihal_get_ch_reg_idx((((*((*(ctx)).evtr)).id) as u32)), gsihal_get_ch_reg_mask((((*((*(ctx)).evtr)).id) as u32)), (((!((0 as i32)))) as u32));
            }
        } else {
            __gsi_config_ieob_irq(((((*(gsi_ctx)).per).ee) as i32), (((((1 as i32)) << (((((*((*(ctx)).evtr)).id) as i32)) as u32))) as u32), (((!((0 as i32)))) as u32));
        }
        {
            {  };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d set gsi_ctx evtr_id %d to %d mode\n\0".as_ptr()) as *const u8), ((b"gsi_config_channel_mode\0".as_ptr()) as *const u8), (4671 as i32), (((*((*(ctx)).evtr)).id) as i32), mode);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d set gsi_ctx evtr_id %d to %d mode\n\0".as_ptr()) as *const u8), ((b"gsi_config_channel_mode\0".as_ptr()) as *const u8), (4671 as i32), (((*((*(ctx)).evtr)).id) as i32), mode);
                    }
                }
            }
        }
        if ((((((((*(gsi_ctx)).per).ver) == ((((5 as i32)) as u32)))) || (((((*(gsi_ctx)).per).ver) == ((((6 as i32)) as u32)))))) && ((!(((*(gsi_ctx)).per).skip_ieob_mask_wa)))) {
            let mut src: u32 = gsihal_read_reg_n((((19 as i32)) as u32), ((*(gsi_ctx)).per).ee);
            if (((src) & ((((((1 as i32)) << (((((*((*(ctx)).evtr)).id) as i32)) as u32))) as u32)))) != 0 {
                if ((((*(gsi_ctx)).per).ver) >= ((((10 as i32)) as u32))) {
                    __gsi_config_ieob_irq_k(((((*(gsi_ctx)).per).ee) as i32), gsihal_get_ch_reg_idx((((*((*(ctx)).evtr)).id) as u32)), gsihal_get_ch_reg_mask((((*((*(ctx)).evtr)).id) as u32)), (0 as u32));
                    gsihal_write_reg_nk((((133 as i32)) as u32), ((*(gsi_ctx)).per).ee, gsihal_get_ch_reg_idx((((*((*(ctx)).evtr)).id) as u32)), gsihal_get_ch_reg_mask((((*((*(ctx)).evtr)).id) as u32)));
                } else {
                    __gsi_config_ieob_irq(((((*(gsi_ctx)).per).ee) as i32), (((((1 as i32)) << (((((*((*(ctx)).evtr)).id) as i32)) as u32))) as u32), (0 as u32));
                    gsihal_write_reg_n((((20 as i32)) as u32), ((*(gsi_ctx)).per).ee, (((((1 as i32)) << (((((*((*(ctx)).evtr)).id) as i32)) as u32))) as u32));
                }
                spin_unlock_irqrestore((((&raw mut (*(gsi_ctx)).slock)) as *mut spinlock), flags);
                {
                    {
                        (1 as i32);
                        flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut ((*((*(ctx)).evtr)).ring).slock)) as *mut spinlock)));
                    }
                    {
                    }
                    {
                    }
                }
                chan_mode = ((atomic_xchg((((&raw mut (*(ctx)).poll_mode)) as *mut atomic_t), (1 as i32))) as u32);
                spin_unlock_irqrestore((((&raw mut ((*((*(ctx)).evtr)).ring).slock)) as *mut spinlock), flags);
                { let __lp = ((&raw mut ((*(ctx)).stats).poll_pending_irq)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                {
                    {  };
                    if !(gsi_ctx).is_null() {
                        {
                            if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                                ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d IEOB WA pnd cnt = %ld prvmode = %d\n\0".as_ptr()) as *const u8), ((b"gsi_config_channel_mode\0".as_ptr()) as *const u8), (4714 as i32), ((*(ctx)).stats).poll_pending_irq, chan_mode);
                            }
                        }
                        {
                            if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                                ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d IEOB WA pnd cnt = %ld prvmode = %d\n\0".as_ptr()) as *const u8), ((b"gsi_config_channel_mode\0".as_ptr()) as *const u8), (4714 as i32), ((*(ctx)).stats).poll_pending_irq, chan_mode);
                            }
                        }
                    }
                }
                if ((chan_mode) == ((((1 as i32)) as u32))) {
                    return (0 as i32);
                } else {
                    return ((13 as i32)).wrapping_neg();
                }
            }
        }
        { let __lp = ((&raw mut ((*(ctx)).stats).poll_to_callback)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
    spin_unlock_irqrestore((((&raw mut (*(gsi_ctx)).slock)) as *mut spinlock), flags);
    return (0 as i32);
}

// source line 4728
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsi_get_channel_cfg(mut chan_hdl: u64, mut props: *mut gsi_chan_props, mut scr: *mut gsi_channel_scratch) -> i32 {
    let mut ctx: *mut gsi_chan_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gsi_chan_ctx);
    if (!(!(gsi_ctx).is_null())) {
        { {
}
_printk(((b"\x013%s:%d gsi context not allocated\n\0".as_ptr()) as *const u8), ((b"gsi_get_channel_cfg\0".as_ptr()) as *const u8), (4734 as i32)) };
        return ((8 as i32)).wrapping_neg();
    }
    if (((!(!(props).is_null()))) || ((!(!(scr).is_null())))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d bad params props=%pK scr=%pK\n\0".as_ptr()) as *const u8), ((b"gsi_get_channel_cfg\0".as_ptr()) as *const u8), (4739 as i32), props, scr);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d bad params props=%pK scr=%pK\n\0".as_ptr()) as *const u8), ((b"gsi_get_channel_cfg\0".as_ptr()) as *const u8), (4739 as i32), props, scr);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d bad params props=%pK scr=%pK\n\0".as_ptr()) as *const u8), ((b"gsi_get_channel_cfg\0".as_ptr()) as *const u8), (4739 as i32), props, scr);
                    }
                }
            }
        }
        return ((6 as i32)).wrapping_neg();
    }
    if ((chan_hdl) >= ((((*(gsi_ctx)).max_ch) as u64))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d bad params chan_hdl=%lu\n\0".as_ptr()) as *const u8), ((b"gsi_get_channel_cfg\0".as_ptr()) as *const u8), (4744 as i32), chan_hdl);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d bad params chan_hdl=%lu\n\0".as_ptr()) as *const u8), ((b"gsi_get_channel_cfg\0".as_ptr()) as *const u8), (4744 as i32), chan_hdl);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d bad params chan_hdl=%lu\n\0".as_ptr()) as *const u8), ((b"gsi_get_channel_cfg\0".as_ptr()) as *const u8), (4744 as i32), chan_hdl);
                    }
                }
            }
        }
        return ((6 as i32)).wrapping_neg();
    }
    ctx = (((((((&raw mut (*(gsi_ctx)).chan)) as *mut gsi_chan_ctx)).wrapping_offset((chan_hdl) as isize))) as *mut gsi_chan_ctx);
    if (((*(ctx)).state) == ((0 as u32))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d bad state %d\n\0".as_ptr()) as *const u8), ((b"gsi_get_channel_cfg\0".as_ptr()) as *const u8), (4751 as i32), (*(ctx)).state);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d bad state %d\n\0".as_ptr()) as *const u8), ((b"gsi_get_channel_cfg\0".as_ptr()) as *const u8), (4751 as i32), (*(ctx)).state);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d bad state %d\n\0".as_ptr()) as *const u8), ((b"gsi_get_channel_cfg\0".as_ptr()) as *const u8), (4751 as i32), (*(ctx)).state);
                    }
                }
            }
        }
        return ((7 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(ctx)).mlock)) as *mut mutex));
    (*(props)) = (*(ctx)).props;
    (*(scr)) = (*(ctx)).scratch;
    mutex_unlock((((&raw mut (*(ctx)).mlock)) as *mut mutex));
    return (0 as i32);
}

// source line 4764
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsi_set_channel_cfg(mut chan_hdl: u64, mut props: *mut gsi_chan_props, mut scr: *mut gsi_channel_scratch) -> i32 {
    let mut ctx: *mut gsi_chan_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gsi_chan_ctx);
    if (!(!(gsi_ctx).is_null())) {
        { {
}
_printk(((b"\x013%s:%d gsi context not allocated\n\0".as_ptr()) as *const u8), ((b"gsi_set_channel_cfg\0".as_ptr()) as *const u8), (4770 as i32)) };
        return ((8 as i32)).wrapping_neg();
    }
    if (((!(!(props).is_null()))) || ((gsi_validate_channel_props(props)) != 0)) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d bad params props=%pK\n\0".as_ptr()) as *const u8), ((b"gsi_set_channel_cfg\0".as_ptr()) as *const u8), (4775 as i32), props);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d bad params props=%pK\n\0".as_ptr()) as *const u8), ((b"gsi_set_channel_cfg\0".as_ptr()) as *const u8), (4775 as i32), props);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d bad params props=%pK\n\0".as_ptr()) as *const u8), ((b"gsi_set_channel_cfg\0".as_ptr()) as *const u8), (4775 as i32), props);
                    }
                }
            }
        }
        return ((6 as i32)).wrapping_neg();
    }
    if ((chan_hdl) >= ((((*(gsi_ctx)).max_ch) as u64))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d bad params chan_hdl=%lu\n\0".as_ptr()) as *const u8), ((b"gsi_set_channel_cfg\0".as_ptr()) as *const u8), (4780 as i32), chan_hdl);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d bad params chan_hdl=%lu\n\0".as_ptr()) as *const u8), ((b"gsi_set_channel_cfg\0".as_ptr()) as *const u8), (4780 as i32), chan_hdl);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d bad params chan_hdl=%lu\n\0".as_ptr()) as *const u8), ((b"gsi_set_channel_cfg\0".as_ptr()) as *const u8), (4780 as i32), chan_hdl);
                    }
                }
            }
        }
        return ((6 as i32)).wrapping_neg();
    }
    ctx = (((((((&raw mut (*(gsi_ctx)).chan)) as *mut gsi_chan_ctx)).wrapping_offset((chan_hdl) as isize))) as *mut gsi_chan_ctx);
    if (((*(ctx)).state) != ((((1 as i32)) as u32))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d bad state %d\n\0".as_ptr()) as *const u8), ((b"gsi_set_channel_cfg\0".as_ptr()) as *const u8), (4787 as i32), (*(ctx)).state);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d bad state %d\n\0".as_ptr()) as *const u8), ((b"gsi_set_channel_cfg\0".as_ptr()) as *const u8), (4787 as i32), (*(ctx)).state);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d bad state %d\n\0".as_ptr()) as *const u8), ((b"gsi_set_channel_cfg\0".as_ptr()) as *const u8), (4787 as i32), (*(ctx)).state);
                    }
                }
            }
        }
        return ((7 as i32)).wrapping_neg();
    }
    if ((((((((*(ctx)).props).ch_id) as i32)) != ((((*(props)).ch_id) as i32)))) || (((((*(ctx)).props).evt_ring_hdl) != ((*(props)).evt_ring_hdl)))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d changing immutable fields not supported\n\0".as_ptr()) as *const u8), ((b"gsi_set_channel_cfg\0".as_ptr()) as *const u8), (4793 as i32));
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d changing immutable fields not supported\n\0".as_ptr()) as *const u8), ((b"gsi_set_channel_cfg\0".as_ptr()) as *const u8), (4793 as i32));
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d changing immutable fields not supported\n\0".as_ptr()) as *const u8), ((b"gsi_set_channel_cfg\0".as_ptr()) as *const u8), (4793 as i32));
                    }
                }
            }
        }
        return ((7 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(ctx)).mlock)) as *mut mutex));
    (*(ctx)).props = (*(props));
    if !(scr).is_null() {
        (*(ctx)).scratch = (*(scr));
    }
    gsi_program_chan_ctx((((&raw mut (*(ctx)).props)) as *mut gsi_chan_props), ((*(gsi_ctx)).per).ee, (((if !((*(ctx)).evtr).is_null() { (((*((*(ctx)).evtr)).id) as i32) } else { (255 as i32) })) as u8));
    gsi_init_chan_ring((((&raw mut (*(ctx)).props)) as *mut gsi_chan_props), (((&raw mut (*(ctx)).ring)) as *mut gsi_ring_ctx));
    __gsi_write_channel_scratch(chan_hdl, (*(ctx)).scratch);
    mutex_unlock((((&raw mut (*(ctx)).mlock)) as *mut mutex));
    return (0 as i32);
}

// source line 4813
unsafe extern "C" fn gsi_configure_ieps(mut ver: u32) {
    gsihal_write_reg((((75 as i32)) as u32), (((1 as i32)) as u32));
    gsihal_write_reg((((76 as i32)) as u32), (((2 as i32)) as u32));
    gsihal_write_reg((((77 as i32)) as u32), (((3 as i32)) as u32));
    gsihal_write_reg((((78 as i32)) as u32), (((4 as i32)) as u32));
    gsihal_write_reg((((79 as i32)) as u32), (((5 as i32)) as u32));
    gsihal_write_reg((((80 as i32)) as u32), (((6 as i32)) as u32));
    gsihal_write_reg((((81 as i32)) as u32), (((7 as i32)) as u32));
    gsihal_write_reg((((82 as i32)) as u32), (((8 as i32)) as u32));
    gsihal_write_reg((((83 as i32)) as u32), (((9 as i32)) as u32));
    gsihal_write_reg((((84 as i32)) as u32), (((10 as i32)) as u32));
    gsihal_write_reg((((85 as i32)) as u32), (((11 as i32)) as u32));
    gsihal_write_reg((((86 as i32)) as u32), (((12 as i32)) as u32));
    gsihal_write_reg((((87 as i32)) as u32), (((13 as i32)) as u32));
    gsihal_write_reg((((88 as i32)) as u32), (((14 as i32)) as u32));
    gsihal_write_reg((((89 as i32)) as u32), (((15 as i32)) as u32));
    gsihal_write_reg((((90 as i32)) as u32), (((16 as i32)) as u32));
    if ((ver) >= ((((6 as i32)) as u32))) {
        gsihal_write_reg((((91 as i32)) as u32), (((17 as i32)) as u32));
    }
    if ((ver) >= ((((9 as i32)) as u32))) {
        gsihal_write_reg((((123 as i32)) as u32), (((18 as i32)) as u32));
    }
    if ((ver) >= ((((10 as i32)) as u32))) {
        gsihal_write_reg((((124 as i32)) as u32), (((19 as i32)) as u32));
    }
}

// source line 4847
unsafe extern "C" fn gsi_configure_bck_prs_matrix() {
    gsihal_write_reg((((92 as i32)) as u32), (4294967294 as u32));
    gsihal_write_reg((((93 as i32)) as u32), (4294967295 as u32));
    gsihal_write_reg((((94 as i32)) as u32), (4294967231 as u32));
    gsihal_write_reg((((95 as i32)) as u32), (4294967295 as u32));
    gsihal_write_reg((((96 as i32)) as u32), (4294963199 as u32));
    gsihal_write_reg((((97 as i32)) as u32), (4294967295 as u32));
    gsihal_write_reg((((98 as i32)) as u32), (4294963199 as u32));
    gsihal_write_reg((((99 as i32)) as u32), (4294967295 as u32));
    gsihal_write_reg((((100 as i32)) as u32), (0 as u32));
    gsihal_write_reg((((101 as i32)) as u32), (0 as u32));
    gsihal_write_reg((((102 as i32)) as u32), (4194303999 as u32));
    gsihal_write_reg((((103 as i32)) as u32), (4294967295 as u32));
    gsihal_write_reg((((104 as i32)) as u32), (4194303999 as u32));
    gsihal_write_reg((((105 as i32)) as u32), (4294967295 as u32));
    gsihal_write_reg((((106 as i32)) as u32), (4294967295 as u32));
    gsihal_write_reg((((107 as i32)) as u32), (4294967294 as u32));
    gsihal_write_reg((((108 as i32)) as u32), (4294967295 as u32));
    gsihal_write_reg((((109 as i32)) as u32), (4294963199 as u32));
    gsihal_write_reg((((110 as i32)) as u32), (4294967295 as u32));
    gsihal_write_reg((((111 as i32)) as u32), (4294959103 as u32));
    gsihal_write_reg((((112 as i32)) as u32), (4294967295 as u32));
    gsihal_write_reg((((113 as i32)) as u32), (4278452223 as u32));
}

// source line 4877
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsi_configure_regs(mut per_base_addr: u64, mut ver: u32) -> i32 {
    if (!(!(gsi_ctx).is_null())) {
        { {
}
_printk(((b"\x013%s:%d gsi context not allocated\n\0".as_ptr()) as *const u8), ((b"gsi_configure_regs\0".as_ptr()) as *const u8), (4880 as i32)) };
        return ((8 as i32)).wrapping_neg();
    }
    if (!(!((*(gsi_ctx)).base).is_null())) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d access to GSI HW has not been mapped\n\0".as_ptr()) as *const u8), ((b"gsi_configure_regs\0".as_ptr()) as *const u8), (4885 as i32));
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d access to GSI HW has not been mapped\n\0".as_ptr()) as *const u8), ((b"gsi_configure_regs\0".as_ptr()) as *const u8), (4885 as i32));
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d access to GSI HW has not been mapped\n\0".as_ptr()) as *const u8), ((b"gsi_configure_regs\0".as_ptr()) as *const u8), (4885 as i32));
                    }
                }
            }
        }
        return ((6 as i32)).wrapping_neg();
    }
    if ((((ver) <= ((0 as u32)))) || (((ver) >= ((((14 as i32)) as u32))))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d Incorrect version %d\n\0".as_ptr()) as *const u8), ((b"gsi_configure_regs\0".as_ptr()) as *const u8), (4890 as i32), ver);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d Incorrect version %d\n\0".as_ptr()) as *const u8), ((b"gsi_configure_regs\0".as_ptr()) as *const u8), (4890 as i32), ver);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d Incorrect version %d\n\0".as_ptr()) as *const u8), ((b"gsi_configure_regs\0".as_ptr()) as *const u8), (4890 as i32), ver);
                    }
                }
            }
        }
        return ((1 as i32)).wrapping_neg();
    }
    gsihal_write_reg((((114 as i32)) as u32), (0 as u32));
    gsihal_write_reg((((115 as i32)) as u32), ((per_base_addr) as u32));
    gsi_configure_bck_prs_matrix();
    gsi_configure_ieps(ver);
    return (0 as i32);
}

// source line 4903
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsi_enable_fw(mut gsi_base_addr: u64, mut gsi_size: u32, mut ver: u32) -> i32 {
    let mut gsi_cfg: gsihal_reg_gsi_cfg = core::mem::zeroed::<gsihal_reg_gsi_cfg>();
    if ((((ver) <= ((0 as u32)))) || (((ver) >= ((((14 as i32)) as u32))))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d Incorrect version %d\n\0".as_ptr()) as *const u8), ((b"gsi_enable_fw\0".as_ptr()) as *const u8), (4908 as i32), ver);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d Incorrect version %d\n\0".as_ptr()) as *const u8), ((b"gsi_enable_fw\0".as_ptr()) as *const u8), (4908 as i32), ver);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d Incorrect version %d\n\0".as_ptr()) as *const u8), ((b"gsi_enable_fw\0".as_ptr()) as *const u8), (4908 as i32), ver);
                    }
                }
            }
        }
        return ((1 as i32)).wrapping_neg();
    }
    (gsi_cfg).gsi_enable = (((1 as i32)) as u32);
    (gsi_cfg).double_mcs_clk_freq = (((1 as i32)) as u32);
    (gsi_cfg).uc_is_mcs = (0 as u32);
    (gsi_cfg).gsi_pwr_clps = (0 as u32);
    (gsi_cfg).bp_mtrix_disable = (0 as u32);
    if ((ver) >= ((((2 as i32)) as u32))) {
        gsihal_write_reg((((116 as i32)) as u32), (((1 as i32)) as u32));
        (gsi_cfg).mcs_enable = (0 as u32);
    } else {
        (gsi_cfg).mcs_enable = (((1 as i32)) as u32);
    }
    if ((ver) >= ((((6 as i32)) as u32))) {
        (gsi_cfg).sleep_clk_div = (((2 as i32)) as u32);
    }
    gsihal_write_reg_fields((((117 as i32)) as u32), (((((&raw mut (gsi_cfg))) as *mut gsihal_reg_gsi_cfg)) as *const core::ffi::c_void));
    return (0 as i32);
}

// source line 4937
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsi_get_inst_ram_offset_and_size(mut base_offset: *mut u64, mut size: *mut u64, mut ver: u32) {
    if (!(!(gsi_ctx).is_null())) {
        { {
}
_printk(((b"\x013%s:%d gsi context not allocated\n\0".as_ptr()) as *const u8), ((b"gsi_get_inst_ram_offset_and_size\0".as_ptr()) as *const u8), (4941 as i32)) };
        return;
    }
    if !(size).is_null() {
        (*(size)) = gsihal_get_inst_ram_size();
    }
    if !(base_offset).is_null() {
        (*(base_offset)) = ((gsihal_get_reg_n_ofst((((122 as i32)) as u32), (0 as u32))) as u64);
    }
}

// source line 4957
unsafe extern "C" fn gsi_dump_halt_debug_reg(mut chan_idx: u32, mut ee: u32) {
    let mut ch_k_cntxt_0: gsihal_reg_ch_k_cntxt_0 = core::mem::zeroed::<gsihal_reg_ch_k_cntxt_0>();
    {
        { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d DEBUG_PC_FOR_DEBUG = 0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_dump_halt_debug_reg\0".as_ptr()) as *const u8), (4962 as i32), gsihal_read_reg((((148 as i32)) as u32)));
 };
        if !(gsi_ctx).is_null() {
            {
                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d DEBUG_PC_FOR_DEBUG = 0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_dump_halt_debug_reg\0".as_ptr()) as *const u8), (4962 as i32), gsihal_read_reg((((148 as i32)) as u32)));
                }
            }
            {
                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d DEBUG_PC_FOR_DEBUG = 0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_dump_halt_debug_reg\0".as_ptr()) as *const u8), (4962 as i32), gsihal_read_reg((((148 as i32)) as u32)));
                }
            }
        }
    }
    {
        { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d GSI_DEBUG_BUSY_REG 0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_dump_halt_debug_reg\0".as_ptr()) as *const u8), (4965 as i32), gsihal_read_reg((((149 as i32)) as u32)));
 };
        if !(gsi_ctx).is_null() {
            {
                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d GSI_DEBUG_BUSY_REG 0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_dump_halt_debug_reg\0".as_ptr()) as *const u8), (4965 as i32), gsihal_read_reg((((149 as i32)) as u32)));
                }
            }
            {
                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d GSI_DEBUG_BUSY_REG 0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_dump_halt_debug_reg\0".as_ptr()) as *const u8), (4965 as i32), gsihal_read_reg((((149 as i32)) as u32)));
                }
            }
        }
    }
    {
        { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d GSI_EE_n_CNTXT_GLOB_IRQ_EN_OFFS = 0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_dump_halt_debug_reg\0".as_ptr()) as *const u8), (4968 as i32), gsihal_read_reg_n((((4 as i32)) as u32), ((*(gsi_ctx)).per).ee));
 };
        if !(gsi_ctx).is_null() {
            {
                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d GSI_EE_n_CNTXT_GLOB_IRQ_EN_OFFS = 0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_dump_halt_debug_reg\0".as_ptr()) as *const u8), (4968 as i32), gsihal_read_reg_n((((4 as i32)) as u32), ((*(gsi_ctx)).per).ee));
                }
            }
            {
                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d GSI_EE_n_CNTXT_GLOB_IRQ_EN_OFFS = 0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_dump_halt_debug_reg\0".as_ptr()) as *const u8), (4968 as i32), gsihal_read_reg_n((((4 as i32)) as u32), ((*(gsi_ctx)).per).ee));
                }
            }
        }
    }
    {
        { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d GSI_EE_n_CNTXT_GLOB_IRQ_STTS_OFFS IRQ type = 0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_dump_halt_debug_reg\0".as_ptr()) as *const u8), (4971 as i32), gsihal_read_reg_n((((4 as i32)) as u32), ((*(gsi_ctx)).per).ee));
 };
        if !(gsi_ctx).is_null() {
            {
                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d GSI_EE_n_CNTXT_GLOB_IRQ_STTS_OFFS IRQ type = 0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_dump_halt_debug_reg\0".as_ptr()) as *const u8), (4971 as i32), gsihal_read_reg_n((((4 as i32)) as u32), ((*(gsi_ctx)).per).ee));
                }
            }
            {
                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d GSI_EE_n_CNTXT_GLOB_IRQ_STTS_OFFS IRQ type = 0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_dump_halt_debug_reg\0".as_ptr()) as *const u8), (4971 as i32), gsihal_read_reg_n((((4 as i32)) as u32), ((*(gsi_ctx)).per).ee));
                }
            }
        }
    }
    {
        { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d GSI_EE_n_CNTXT_SCRATCH_0_OFFS = 0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_dump_halt_debug_reg\0".as_ptr()) as *const u8), (4974 as i32), gsihal_read_reg_n((((36 as i32)) as u32), ((*(gsi_ctx)).per).ee));
 };
        if !(gsi_ctx).is_null() {
            {
                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d GSI_EE_n_CNTXT_SCRATCH_0_OFFS = 0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_dump_halt_debug_reg\0".as_ptr()) as *const u8), (4974 as i32), gsihal_read_reg_n((((36 as i32)) as u32), ((*(gsi_ctx)).per).ee));
                }
            }
            {
                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d GSI_EE_n_CNTXT_SCRATCH_0_OFFS = 0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_dump_halt_debug_reg\0".as_ptr()) as *const u8), (4974 as i32), gsihal_read_reg_n((((36 as i32)) as u32), ((*(gsi_ctx)).per).ee));
                }
            }
        }
    }
    if ((((*(gsi_ctx)).per).ver) >= ((((8 as i32)) as u32))) {
        { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d GSI_EE_n_GSI_CH_k_SCRATCH_4 = 0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_dump_halt_debug_reg\0".as_ptr()) as *const u8), (4977 as i32), gsihal_read_reg_nk((((60 as i32)) as u32), ee, chan_idx));
 };
        if !(gsi_ctx).is_null() {
            {
                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d GSI_EE_n_GSI_CH_k_SCRATCH_4 = 0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_dump_halt_debug_reg\0".as_ptr()) as *const u8), (4977 as i32), gsihal_read_reg_nk((((60 as i32)) as u32), ee, chan_idx));
                }
            }
            {
                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d GSI_EE_n_GSI_CH_k_SCRATCH_4 = 0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_dump_halt_debug_reg\0".as_ptr()) as *const u8), (4977 as i32), gsihal_read_reg_nk((((60 as i32)) as u32), ee, chan_idx));
                }
            }
        }
    }
    gsihal_read_reg_nk_fields((((8 as i32)) as u32), ee, chan_idx, (((((&raw mut (ch_k_cntxt_0))) as *mut gsihal_reg_ch_k_cntxt_0)) as *mut core::ffi::c_void));
    {
        { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d Q6 channel [%d] state =  %d\n\0".as_ptr()) as *const u8), ((b"gsi_dump_halt_debug_reg\0".as_ptr()) as *const u8), (4980 as i32), chan_idx, (ch_k_cntxt_0).chstate);
 };
        if !(gsi_ctx).is_null() {
            {
                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d Q6 channel [%d] state =  %d\n\0".as_ptr()) as *const u8), ((b"gsi_dump_halt_debug_reg\0".as_ptr()) as *const u8), (4980 as i32), chan_idx, (ch_k_cntxt_0).chstate);
                }
            }
            {
                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d Q6 channel [%d] state =  %d\n\0".as_ptr()) as *const u8), ((b"gsi_dump_halt_debug_reg\0".as_ptr()) as *const u8), (4980 as i32), chan_idx, (ch_k_cntxt_0).chstate);
                }
            }
        }
    }
}

// source line 4983
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsi_halt_channel_ee(mut chan_idx: u32, mut ee: u32, mut code: *mut i32) -> i32 {
    let mut op: u32 = 0 as u32;
    let mut cmd: gsihal_reg_gsi_ee_generic_cmd = core::mem::zeroed::<gsihal_reg_gsi_ee_generic_cmd>();
    let mut res: i32 = 0 as i32;
    '__lbl_free_lock: {
        op = (((1 as i32)) as u32);
        if (!(!(gsi_ctx).is_null())) {
            { {
}
_printk(((b"\x013%s:%d gsi context not allocated\n\0".as_ptr()) as *const u8), ((b"gsi_halt_channel_ee\0".as_ptr()) as *const u8), (4990 as i32)) };
            return ((8 as i32)).wrapping_neg();
        }
        if ((((chan_idx) >= ((*(gsi_ctx)).max_ch))) || ((!(!(code).is_null())))) {
            {
                { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d bad params chan_idx=%d\n\0".as_ptr()) as *const u8), ((b"gsi_halt_channel_ee\0".as_ptr()) as *const u8), (4995 as i32), chan_idx);
 };
                if !(gsi_ctx).is_null() {
                    {
                        if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d bad params chan_idx=%d\n\0".as_ptr()) as *const u8), ((b"gsi_halt_channel_ee\0".as_ptr()) as *const u8), (4995 as i32), chan_idx);
                        }
                    }
                    {
                        if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d bad params chan_idx=%d\n\0".as_ptr()) as *const u8), ((b"gsi_halt_channel_ee\0".as_ptr()) as *const u8), (4995 as i32), chan_idx);
                        }
                    }
                }
            }
            return ((6 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*(gsi_ctx)).mlock)) as *mut mutex));
        __gsi_config_glob_irq(((((*(gsi_ctx)).per).ee) as i32), gsihal_get_glob_irq_en_gp_int1_mask(), (((!((0 as i32)))) as u32));
        reinit_completion((((&raw mut (*(gsi_ctx)).gen_ee_cmd_compl)) as *mut completion));
        __anon_rec_8aec22c6d3f6::__fld_set_val((((&raw mut ((*(gsi_ctx)).scratch).word0)) as *mut __anon_rec_8aec22c6d3f6), gsihal_read_reg_n((((36 as i32)) as u32), ((*(gsi_ctx)).per).ee));
        __anon_rec_f9cded972df7::__bf_set_generic_ee_cmd_return_code(((__anon_rec_8aec22c6d3f6::__fld_ptr_s((((&raw mut ((*(gsi_ctx)).scratch).word0)) as *mut __anon_rec_8aec22c6d3f6))) as *mut __anon_rec_f9cded972df7), (0 as u32));
        gsihal_write_reg_n((((36 as i32)) as u32), ((*(gsi_ctx)).per).ee, __anon_rec_8aec22c6d3f6::__fld_get_val((((&raw mut ((*(gsi_ctx)).scratch).word0)) as *const __anon_rec_8aec22c6d3f6)));
        { let __lp = ((&raw mut ((*(gsi_ctx)).gen_ee_cmd_dbg).halt_channel)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        (cmd).opcode = op;
        (cmd).virt_chan_idx = chan_idx;
        (cmd).ee = ee;
        gsihal_write_reg_n_fields((((118 as i32)) as u32), ((*(gsi_ctx)).per).ee, (((((&raw mut (cmd))) as *mut gsihal_reg_gsi_ee_generic_cmd)) as *const core::ffi::c_void));
        res = ((wait_for_completion_timeout((((&raw mut (*(gsi_ctx)).gen_ee_cmd_compl)) as *mut completion), msecs_to_jiffies((((1500 as i32)) as u32)))) as i32);
        if ((res) == ((0 as i32))) {
            {
                { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d chan_idx=%u ee=%u timed out\n\0".as_ptr()) as *const u8), ((b"gsi_halt_channel_ee\0".as_ptr()) as *const u8), (5019 as i32), chan_idx, ee);
 };
                if !(gsi_ctx).is_null() {
                    {
                        if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d chan_idx=%u ee=%u timed out\n\0".as_ptr()) as *const u8), ((b"gsi_halt_channel_ee\0".as_ptr()) as *const u8), (5019 as i32), chan_idx, ee);
                        }
                    }
                    {
                        if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d chan_idx=%u ee=%u timed out\n\0".as_ptr()) as *const u8), ((b"gsi_halt_channel_ee\0".as_ptr()) as *const u8), (5019 as i32), chan_idx, ee);
                        }
                    }
                }
            }
            res = ((11 as i32)).wrapping_neg();
            break '__lbl_free_lock;
        }
        __anon_rec_8aec22c6d3f6::__fld_set_val((((&raw mut ((*(gsi_ctx)).scratch).word0)) as *mut __anon_rec_8aec22c6d3f6), gsihal_read_reg_n((((36 as i32)) as u32), ((*(gsi_ctx)).per).ee));
        if ((((__anon_rec_f9cded972df7::__bf_get_generic_ee_cmd_return_code(((__anon_rec_8aec22c6d3f6::__fld_ptr_s((((&raw mut ((*(gsi_ctx)).scratch).word0)) as *mut __anon_rec_8aec22c6d3f6))) as *const __anon_rec_f9cded972df7))) as i32)) == ((6 as i32))) {
            {
                {  };
                if !(gsi_ctx).is_null() {
                    {
                        if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d chan_idx=%u ee=%u busy try again\n\0".as_ptr()) as *const u8), ((b"gsi_halt_channel_ee\0".as_ptr()) as *const u8), (5028 as i32), chan_idx, ee);
                        }
                    }
                    {
                        if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d chan_idx=%u ee=%u busy try again\n\0".as_ptr()) as *const u8), ((b"gsi_halt_channel_ee\0".as_ptr()) as *const u8), (5028 as i32), chan_idx, ee);
                        }
                    }
                }
            }
            (*(code)) = (6 as i32);
            res = ((12 as i32)).wrapping_neg();
            break '__lbl_free_lock;
        }
        if ((((__anon_rec_f9cded972df7::__bf_get_generic_ee_cmd_return_code(((__anon_rec_8aec22c6d3f6::__fld_ptr_s((((&raw mut ((*(gsi_ctx)).scratch).word0)) as *mut __anon_rec_8aec22c6d3f6))) as *const __anon_rec_f9cded972df7))) as i32)) == ((0 as i32))) {
            {
                { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d No response received\n\0".as_ptr()) as *const u8), ((b"gsi_halt_channel_ee\0".as_ptr()) as *const u8), (5034 as i32));
 };
                if !(gsi_ctx).is_null() {
                    {
                        if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d No response received\n\0".as_ptr()) as *const u8), ((b"gsi_halt_channel_ee\0".as_ptr()) as *const u8), (5034 as i32));
                        }
                    }
                    {
                        if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d No response received\n\0".as_ptr()) as *const u8), ((b"gsi_halt_channel_ee\0".as_ptr()) as *const u8), (5034 as i32));
                        }
                    }
                }
            }
            gsi_dump_halt_debug_reg(chan_idx, ee);
            usleep_range((((1000 as i32)) as u64), (((2000 as i32)) as u64));
            {
                { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d Reading after usleep scratch 0 reg\n\0".as_ptr()) as *const u8), ((b"gsi_halt_channel_ee\0".as_ptr()) as *const u8), (5037 as i32));
 };
                if !(gsi_ctx).is_null() {
                    {
                        if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d Reading after usleep scratch 0 reg\n\0".as_ptr()) as *const u8), ((b"gsi_halt_channel_ee\0".as_ptr()) as *const u8), (5037 as i32));
                        }
                    }
                    {
                        if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d Reading after usleep scratch 0 reg\n\0".as_ptr()) as *const u8), ((b"gsi_halt_channel_ee\0".as_ptr()) as *const u8), (5037 as i32));
                        }
                    }
                }
            }
            __anon_rec_8aec22c6d3f6::__fld_set_val((((&raw mut ((*(gsi_ctx)).scratch).word0)) as *mut __anon_rec_8aec22c6d3f6), gsihal_read_reg_n((((36 as i32)) as u32), ((*(gsi_ctx)).per).ee));
            if ((((__anon_rec_f9cded972df7::__bf_get_generic_ee_cmd_return_code(((__anon_rec_8aec22c6d3f6::__fld_ptr_s((((&raw mut ((*(gsi_ctx)).scratch).word0)) as *mut __anon_rec_8aec22c6d3f6))) as *const __anon_rec_f9cded972df7))) as i32)) == ((0 as i32))) {
                {
                    { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d No response received second attempt\n\0".as_ptr()) as *const u8), ((b"gsi_halt_channel_ee\0".as_ptr()) as *const u8), (5041 as i32));
 };
                    if !(gsi_ctx).is_null() {
                        {
                            if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                                ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d No response received second attempt\n\0".as_ptr()) as *const u8), ((b"gsi_halt_channel_ee\0".as_ptr()) as *const u8), (5041 as i32));
                            }
                        }
                        {
                            if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                                ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d No response received second attempt\n\0".as_ptr()) as *const u8), ((b"gsi_halt_channel_ee\0".as_ptr()) as *const u8), (5041 as i32));
                            }
                        }
                    }
                }
                gsi_dump_halt_debug_reg(chan_idx, ee);
                res = ((1 as i32)).wrapping_neg();
                break '__lbl_free_lock;
            }
        }
        res = (0 as i32);
        (*(code)) = ((__anon_rec_f9cded972df7::__bf_get_generic_ee_cmd_return_code(((__anon_rec_8aec22c6d3f6::__fld_ptr_s((((&raw mut ((*(gsi_ctx)).scratch).word0)) as *mut __anon_rec_8aec22c6d3f6))) as *const __anon_rec_f9cded972df7))) as i32);
    } // label: free_lock
    __gsi_config_glob_irq(((((*(gsi_ctx)).per).ee) as i32), gsihal_get_glob_irq_en_gp_int1_mask(), (0 as u32));
    mutex_unlock((((&raw mut (*(gsi_ctx)).mlock)) as *mut mutex));
    return res;
    0 as i32
}

// source line 5059
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsi_alloc_channel_ee(mut chan_idx: u32, mut ee: u32, mut code: *mut i32) -> i32 {
    let mut op: u32 = 0 as u32;
    let mut ctx: *mut gsi_chan_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gsi_chan_ctx);
    let mut cmd: gsihal_reg_gsi_ee_generic_cmd = core::mem::zeroed::<gsihal_reg_gsi_ee_generic_cmd>();
    let mut res: i32 = 0 as i32;
    '__lbl_free_lock: {
        op = (((2 as i32)) as u32);
        if ((((chan_idx) >= ((*(gsi_ctx)).max_ch))) || ((!(!(code).is_null())))) {
            {
                { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d bad params chan_idx=%d\n\0".as_ptr()) as *const u8), ((b"gsi_alloc_channel_ee\0".as_ptr()) as *const u8), (5067 as i32), chan_idx);
 };
                if !(gsi_ctx).is_null() {
                    {
                        if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d bad params chan_idx=%d\n\0".as_ptr()) as *const u8), ((b"gsi_alloc_channel_ee\0".as_ptr()) as *const u8), (5067 as i32), chan_idx);
                        }
                    }
                    {
                        if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d bad params chan_idx=%d\n\0".as_ptr()) as *const u8), ((b"gsi_alloc_channel_ee\0".as_ptr()) as *const u8), (5067 as i32), chan_idx);
                        }
                    }
                }
            }
            return ((6 as i32)).wrapping_neg();
        }
        if ((ee) == ((0 as u32))) {
            return gsi_alloc_ap_channel(chan_idx);
        }
        mutex_lock((((&raw mut (*(gsi_ctx)).mlock)) as *mut mutex));
        __gsi_config_glob_irq(((((*(gsi_ctx)).per).ee) as i32), gsihal_get_glob_irq_en_gp_int1_mask(), (((!((0 as i32)))) as u32));
        reinit_completion((((&raw mut (*(gsi_ctx)).gen_ee_cmd_compl)) as *mut completion));
        __anon_rec_8aec22c6d3f6::__fld_set_val((((&raw mut ((*(gsi_ctx)).scratch).word0)) as *mut __anon_rec_8aec22c6d3f6), gsihal_read_reg_n((((36 as i32)) as u32), ((*(gsi_ctx)).per).ee));
        __anon_rec_f9cded972df7::__bf_set_generic_ee_cmd_return_code(((__anon_rec_8aec22c6d3f6::__fld_ptr_s((((&raw mut ((*(gsi_ctx)).scratch).word0)) as *mut __anon_rec_8aec22c6d3f6))) as *mut __anon_rec_f9cded972df7), (0 as u32));
        gsihal_write_reg_n((((36 as i32)) as u32), ((*(gsi_ctx)).per).ee, __anon_rec_8aec22c6d3f6::__fld_get_val((((&raw mut ((*(gsi_ctx)).scratch).word0)) as *const __anon_rec_8aec22c6d3f6)));
        (cmd).opcode = op;
        (cmd).virt_chan_idx = chan_idx;
        (cmd).ee = ee;
        gsihal_write_reg_n_fields((((118 as i32)) as u32), ((*(gsi_ctx)).per).ee, (((((&raw mut (cmd))) as *mut gsihal_reg_gsi_ee_generic_cmd)) as *const core::ffi::c_void));
        res = ((wait_for_completion_timeout((((&raw mut (*(gsi_ctx)).gen_ee_cmd_compl)) as *mut completion), msecs_to_jiffies((((1500 as i32)) as u32)))) as i32);
        if ((res) == ((0 as i32))) {
            {
                { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d chan_idx=%u ee=%u timed out\n\0".as_ptr()) as *const u8), ((b"gsi_alloc_channel_ee\0".as_ptr()) as *const u8), (5094 as i32), chan_idx, ee);
 };
                if !(gsi_ctx).is_null() {
                    {
                        if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d chan_idx=%u ee=%u timed out\n\0".as_ptr()) as *const u8), ((b"gsi_alloc_channel_ee\0".as_ptr()) as *const u8), (5094 as i32), chan_idx, ee);
                        }
                    }
                    {
                        if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d chan_idx=%u ee=%u timed out\n\0".as_ptr()) as *const u8), ((b"gsi_alloc_channel_ee\0".as_ptr()) as *const u8), (5094 as i32), chan_idx, ee);
                        }
                    }
                }
            }
            res = ((11 as i32)).wrapping_neg();
            break '__lbl_free_lock;
        }
        __anon_rec_8aec22c6d3f6::__fld_set_val((((&raw mut ((*(gsi_ctx)).scratch).word0)) as *mut __anon_rec_8aec22c6d3f6), gsihal_read_reg_n((((36 as i32)) as u32), ((*(gsi_ctx)).per).ee));
        if ((((__anon_rec_f9cded972df7::__bf_get_generic_ee_cmd_return_code(((__anon_rec_8aec22c6d3f6::__fld_ptr_s((((&raw mut ((*(gsi_ctx)).scratch).word0)) as *mut __anon_rec_8aec22c6d3f6))) as *const __anon_rec_f9cded972df7))) as i32)) == ((7 as i32))) {
            {
                {  };
                if !(gsi_ctx).is_null() {
                    {
                        if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d chan_idx=%u ee=%u out of resources\n\0".as_ptr()) as *const u8), ((b"gsi_alloc_channel_ee\0".as_ptr()) as *const u8), (5103 as i32), chan_idx, ee);
                        }
                    }
                    {
                        if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d chan_idx=%u ee=%u out of resources\n\0".as_ptr()) as *const u8), ((b"gsi_alloc_channel_ee\0".as_ptr()) as *const u8), (5103 as i32), chan_idx, ee);
                        }
                    }
                }
            }
            (*(code)) = (7 as i32);
            res = ((4 as i32)).wrapping_neg();
            break '__lbl_free_lock;
        }
        if ((((__anon_rec_f9cded972df7::__bf_get_generic_ee_cmd_return_code(((__anon_rec_8aec22c6d3f6::__fld_ptr_s((((&raw mut ((*(gsi_ctx)).scratch).word0)) as *mut __anon_rec_8aec22c6d3f6))) as *const __anon_rec_f9cded972df7))) as i32)) == ((0 as i32))) {
            {
                { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d No response received\n\0".as_ptr()) as *const u8), ((b"gsi_alloc_channel_ee\0".as_ptr()) as *const u8), (5109 as i32));
 };
                if !(gsi_ctx).is_null() {
                    {
                        if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d No response received\n\0".as_ptr()) as *const u8), ((b"gsi_alloc_channel_ee\0".as_ptr()) as *const u8), (5109 as i32));
                        }
                    }
                    {
                        if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d No response received\n\0".as_ptr()) as *const u8), ((b"gsi_alloc_channel_ee\0".as_ptr()) as *const u8), (5109 as i32));
                        }
                    }
                }
            }
            res = ((1 as i32)).wrapping_neg();
            break '__lbl_free_lock;
        }
        if ((ee) == ((0 as u32))) {
            ctx = (((((((&raw mut (*(gsi_ctx)).chan)) as *mut gsi_chan_ctx)).wrapping_offset((chan_idx) as isize))) as *mut gsi_chan_ctx);
            { let __lp = ((&raw mut ((*((((&raw mut (*(gsi_ctx)).ch_dbg)) as *mut ch_debug_stats)).wrapping_offset((chan_idx) as isize))).ch_allocate)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        }
        res = (0 as i32);
        (*(code)) = ((__anon_rec_f9cded972df7::__bf_get_generic_ee_cmd_return_code(((__anon_rec_8aec22c6d3f6::__fld_ptr_s((((&raw mut ((*(gsi_ctx)).scratch).word0)) as *mut __anon_rec_8aec22c6d3f6))) as *const __anon_rec_f9cded972df7))) as i32);
    } // label: free_lock
    __gsi_config_glob_irq(((((*(gsi_ctx)).per).ee) as i32), gsihal_get_glob_irq_en_gp_int1_mask(), (0 as u32));
    mutex_unlock((((&raw mut (*(gsi_ctx)).mlock)) as *mut mutex));
    return res;
    0 as i32
}

// source line 5128
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsi_enable_flow_control_ee(mut chan_idx: u32, mut ee: u32, mut code: *mut i32) -> i32 {
    let mut op: u32 = 0 as u32;
    let mut ch_k_cntxt_0: gsihal_reg_ch_k_cntxt_0 = core::mem::zeroed::<gsihal_reg_ch_k_cntxt_0>();
    let mut cmd: gsihal_reg_gsi_ee_generic_cmd = core::mem::zeroed::<gsihal_reg_gsi_ee_generic_cmd>();
    let mut curr_state: u32 = 0 as u32;
    let mut res: i32 = 0 as i32;
    '__lbl_free_lock: {
        op = (((3 as i32)) as u32);
        curr_state = (0 as u32);
        if (!(!(gsi_ctx).is_null())) {
            { {
}
_printk(((b"\x013%s:%d gsi context not allocated\n\0".as_ptr()) as *const u8), ((b"gsi_enable_flow_control_ee\0".as_ptr()) as *const u8), (5138 as i32)) };
            return ((8 as i32)).wrapping_neg();
        }
        if ((((chan_idx) >= ((*(gsi_ctx)).max_ch))) || ((!(!(code).is_null())))) {
            {
                { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d bad params chan_idx=%d\n\0".as_ptr()) as *const u8), ((b"gsi_enable_flow_control_ee\0".as_ptr()) as *const u8), (5143 as i32), chan_idx);
 };
                if !(gsi_ctx).is_null() {
                    {
                        if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d bad params chan_idx=%d\n\0".as_ptr()) as *const u8), ((b"gsi_enable_flow_control_ee\0".as_ptr()) as *const u8), (5143 as i32), chan_idx);
                        }
                    }
                    {
                        if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d bad params chan_idx=%d\n\0".as_ptr()) as *const u8), ((b"gsi_enable_flow_control_ee\0".as_ptr()) as *const u8), (5143 as i32), chan_idx);
                        }
                    }
                }
            }
            return ((6 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*(gsi_ctx)).mlock)) as *mut mutex));
        __gsi_config_glob_irq(((((*(gsi_ctx)).per).ee) as i32), gsihal_get_glob_irq_en_gp_int1_mask(), (((!((0 as i32)))) as u32));
        reinit_completion((((&raw mut (*(gsi_ctx)).gen_ee_cmd_compl)) as *mut completion));
        __anon_rec_8aec22c6d3f6::__fld_set_val((((&raw mut ((*(gsi_ctx)).scratch).word0)) as *mut __anon_rec_8aec22c6d3f6), gsihal_read_reg_n((((36 as i32)) as u32), ((*(gsi_ctx)).per).ee));
        __anon_rec_f9cded972df7::__bf_set_generic_ee_cmd_return_code(((__anon_rec_8aec22c6d3f6::__fld_ptr_s((((&raw mut ((*(gsi_ctx)).scratch).word0)) as *mut __anon_rec_8aec22c6d3f6))) as *mut __anon_rec_f9cded972df7), (0 as u32));
        gsihal_write_reg_n((((36 as i32)) as u32), ((*(gsi_ctx)).per).ee, __anon_rec_8aec22c6d3f6::__fld_get_val((((&raw mut ((*(gsi_ctx)).scratch).word0)) as *const __anon_rec_8aec22c6d3f6)));
        { let __lp = ((&raw mut ((*(gsi_ctx)).gen_ee_cmd_dbg).flow_ctrl_channel)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        (cmd).opcode = op;
        (cmd).virt_chan_idx = chan_idx;
        (cmd).ee = ee;
        gsihal_write_reg_n_fields((((118 as i32)) as u32), ((*(gsi_ctx)).per).ee, (((((&raw mut (cmd))) as *mut gsihal_reg_gsi_ee_generic_cmd)) as *const core::ffi::c_void));
        res = ((wait_for_completion_timeout((((&raw mut (*(gsi_ctx)).gen_ee_cmd_compl)) as *mut completion), msecs_to_jiffies((((1500 as i32)) as u32)))) as i32);
        if ((res) == ((0 as i32))) {
            {
                { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d chan_idx=%u ee=%u timed out\n\0".as_ptr()) as *const u8), ((b"gsi_enable_flow_control_ee\0".as_ptr()) as *const u8), (5169 as i32), chan_idx, ee);
 };
                if !(gsi_ctx).is_null() {
                    {
                        if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d chan_idx=%u ee=%u timed out\n\0".as_ptr()) as *const u8), ((b"gsi_enable_flow_control_ee\0".as_ptr()) as *const u8), (5169 as i32), chan_idx, ee);
                        }
                    }
                    {
                        if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d chan_idx=%u ee=%u timed out\n\0".as_ptr()) as *const u8), ((b"gsi_enable_flow_control_ee\0".as_ptr()) as *const u8), (5169 as i32), chan_idx, ee);
                        }
                    }
                }
            }
            res = ((11 as i32)).wrapping_neg();
            break '__lbl_free_lock;
        }
        __anon_rec_8aec22c6d3f6::__fld_set_val((((&raw mut ((*(gsi_ctx)).scratch).word0)) as *mut __anon_rec_8aec22c6d3f6), gsihal_read_reg_n((((36 as i32)) as u32), ((*(gsi_ctx)).per).ee));
        if ((((__anon_rec_f9cded972df7::__bf_get_generic_ee_cmd_return_code(((__anon_rec_8aec22c6d3f6::__fld_ptr_s((((&raw mut ((*(gsi_ctx)).scratch).word0)) as *mut __anon_rec_8aec22c6d3f6))) as *const __anon_rec_f9cded972df7))) as i32)) == ((2 as i32))) {
            {
                {  };
                if !(gsi_ctx).is_null() {
                    {
                        if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d chan_idx=%u ee=%u not in correct state\n\0".as_ptr()) as *const u8), ((b"gsi_enable_flow_control_ee\0".as_ptr()) as *const u8), (5179 as i32), chan_idx, ee);
                        }
                    }
                    {
                        if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d chan_idx=%u ee=%u not in correct state\n\0".as_ptr()) as *const u8), ((b"gsi_enable_flow_control_ee\0".as_ptr()) as *const u8), (5179 as i32), chan_idx, ee);
                        }
                    }
                }
            }
            (*(code)) = (2 as i32);
            res = ((4 as i32)).wrapping_neg();
            break '__lbl_free_lock;
        } else {
            if ((((((__anon_rec_f9cded972df7::__bf_get_generic_ee_cmd_return_code(((__anon_rec_8aec22c6d3f6::__fld_ptr_s((((&raw mut ((*(gsi_ctx)).scratch).word0)) as *mut __anon_rec_8aec22c6d3f6))) as *const __anon_rec_f9cded972df7))) as i32)) == ((4 as i32)))) || (((((__anon_rec_f9cded972df7::__bf_get_generic_ee_cmd_return_code(((__anon_rec_8aec22c6d3f6::__fld_ptr_s((((&raw mut ((*(gsi_ctx)).scratch).word0)) as *mut __anon_rec_8aec22c6d3f6))) as *const __anon_rec_f9cded972df7))) as i32)) == ((5 as i32))))) {
                {
                    { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d chan_idx=%u ee=%u not in correct state\n\0".as_ptr()) as *const u8), ((b"gsi_enable_flow_control_ee\0".as_ptr()) as *const u8), (5188 as i32), chan_idx, ee);
 };
                    if !(gsi_ctx).is_null() {
                        {
                            if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                                ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d chan_idx=%u ee=%u not in correct state\n\0".as_ptr()) as *const u8), ((b"gsi_enable_flow_control_ee\0".as_ptr()) as *const u8), (5188 as i32), chan_idx, ee);
                            }
                        }
                        {
                            if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                                ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d chan_idx=%u ee=%u not in correct state\n\0".as_ptr()) as *const u8), ((b"gsi_enable_flow_control_ee\0".as_ptr()) as *const u8), (5188 as i32), chan_idx, ee);
                            }
                        }
                    }
                }
                {
                    __kabi_asm_gsim_gsi_43();
                    {
                        {
                        }
                        core::hint::unreachable_unchecked();
                    }
                }
            }
        }
        if ((((__anon_rec_f9cded972df7::__bf_get_generic_ee_cmd_return_code(((__anon_rec_8aec22c6d3f6::__fld_ptr_s((((&raw mut ((*(gsi_ctx)).scratch).word0)) as *mut __anon_rec_8aec22c6d3f6))) as *const __anon_rec_f9cded972df7))) as i32)) == ((0 as i32))) {
            {
                { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d No response received\n\0".as_ptr()) as *const u8), ((b"gsi_enable_flow_control_ee\0".as_ptr()) as *const u8), (5192 as i32));
 };
                if !(gsi_ctx).is_null() {
                    {
                        if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d No response received\n\0".as_ptr()) as *const u8), ((b"gsi_enable_flow_control_ee\0".as_ptr()) as *const u8), (5192 as i32));
                        }
                    }
                    {
                        if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d No response received\n\0".as_ptr()) as *const u8), ((b"gsi_enable_flow_control_ee\0".as_ptr()) as *const u8), (5192 as i32));
                        }
                    }
                }
            }
            res = ((1 as i32)).wrapping_neg();
            break '__lbl_free_lock;
        }
        gsihal_read_reg_nk_fields((((8 as i32)) as u32), ((*(gsi_ctx)).per).ee, chan_idx, (((((&raw mut (ch_k_cntxt_0))) as *mut gsihal_reg_ch_k_cntxt_0)) as *mut core::ffi::c_void));
        curr_state = (ch_k_cntxt_0).chstate;
        if ((curr_state) == ((((5 as i32)) as u32))) {
            {
                {  };
                if !(gsi_ctx).is_null() {
                    {
                        if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d ch %u state updated to %u\n\0".as_ptr()) as *const u8), ((b"gsi_enable_flow_control_ee\0".as_ptr()) as *const u8), (5202 as i32), chan_idx, curr_state);
                        }
                    }
                    {
                        if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d ch %u state updated to %u\n\0".as_ptr()) as *const u8), ((b"gsi_enable_flow_control_ee\0".as_ptr()) as *const u8), (5202 as i32), chan_idx, curr_state);
                        }
                    }
                }
            }
            res = (0 as i32);
        } else {
            {
                { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d ch %u state updated to %u incorrect state\n\0".as_ptr()) as *const u8), ((b"gsi_enable_flow_control_ee\0".as_ptr()) as *const u8), (5206 as i32), chan_idx, curr_state);
 };
                if !(gsi_ctx).is_null() {
                    {
                        if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d ch %u state updated to %u incorrect state\n\0".as_ptr()) as *const u8), ((b"gsi_enable_flow_control_ee\0".as_ptr()) as *const u8), (5206 as i32), chan_idx, curr_state);
                        }
                    }
                    {
                        if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d ch %u state updated to %u incorrect state\n\0".as_ptr()) as *const u8), ((b"gsi_enable_flow_control_ee\0".as_ptr()) as *const u8), (5206 as i32), chan_idx, curr_state);
                        }
                    }
                }
            }
            res = ((1 as i32)).wrapping_neg();
        }
        (*(code)) = ((__anon_rec_f9cded972df7::__bf_get_generic_ee_cmd_return_code(((__anon_rec_8aec22c6d3f6::__fld_ptr_s((((&raw mut ((*(gsi_ctx)).scratch).word0)) as *mut __anon_rec_8aec22c6d3f6))) as *const __anon_rec_f9cded972df7))) as i32);
    } // label: free_lock
    __gsi_config_glob_irq(((((*(gsi_ctx)).per).ee) as i32), gsihal_get_glob_irq_en_gp_int1_mask(), (0 as u32));
    mutex_unlock((((&raw mut (*(gsi_ctx)).mlock)) as *mut mutex));
    return res;
    0 as i32
}

// source line 5219
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsi_flow_control_ee(mut chan_idx: u32, mut ep_id: i32, mut ee: u32, mut enable: bool, mut prmy_scnd_fc: bool, mut code: *mut i32) -> i32 {
    let mut cmd: gsihal_reg_gsi_ee_generic_cmd = core::mem::zeroed::<gsihal_reg_gsi_ee_generic_cmd>();
    let mut op: u32 = 0 as u32;
    let mut res: i32 = 0 as i32;
    let mut wait_due_pending: i32 = 0 as i32;
    let mut fc_pending: u32 = 0 as u32;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                op = (((if (((enable) as i32)) != 0 { (3 as i32) } else { (4 as i32) })) as u32);
                wait_due_pending = (0 as i32);
                fc_pending = (0 as u32);
                if (!(!(gsi_ctx).is_null())) {
                    { {
}
_printk(((b"\x013%s:%d gsi context not allocated\n\0".as_ptr()) as *const u8), ((b"gsi_flow_control_ee\0".as_ptr()) as *const u8), (5231 as i32)) };
                    return ((8 as i32)).wrapping_neg();
                }
                if ((((chan_idx) >= ((*(gsi_ctx)).max_ch))) || ((!(!(code).is_null())))) {
                    {
                        { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d bad params chan_idx=%d\n\0".as_ptr()) as *const u8), ((b"gsi_flow_control_ee\0".as_ptr()) as *const u8), (5236 as i32), chan_idx);
 };
                        if !(gsi_ctx).is_null() {
                            {
                                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d bad params chan_idx=%d\n\0".as_ptr()) as *const u8), ((b"gsi_flow_control_ee\0".as_ptr()) as *const u8), (5236 as i32), chan_idx);
                                }
                            }
                            {
                                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d bad params chan_idx=%d\n\0".as_ptr()) as *const u8), ((b"gsi_flow_control_ee\0".as_ptr()) as *const u8), (5236 as i32), chan_idx);
                                }
                            }
                        }
                    }
                    return ((6 as i32)).wrapping_neg();
                }
                {
                    {  };
                    if !(gsi_ctx).is_null() {
                        {
                            if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                                ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d GSI flow control opcode=%d, ch_id=%d\n\0".as_ptr()) as *const u8), ((b"gsi_flow_control_ee\0".as_ptr()) as *const u8), (5240 as i32), op, chan_idx);
                            }
                        }
                        {
                            if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                                ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d GSI flow control opcode=%d, ch_id=%d\n\0".as_ptr()) as *const u8), ((b"gsi_flow_control_ee\0".as_ptr()) as *const u8), (5240 as i32), op, chan_idx);
                            }
                        }
                    }
                }
                mutex_lock((((&raw mut (*(gsi_ctx)).mlock)) as *mut mutex));
                __gsi_config_glob_irq(((((*(gsi_ctx)).per).ee) as i32), gsihal_get_glob_irq_en_gp_int1_mask(), (((!((0 as i32)))) as u32));
                reinit_completion((((&raw mut (*(gsi_ctx)).gen_ee_cmd_compl)) as *mut completion));
                __anon_rec_8aec22c6d3f6::__fld_set_val((((&raw mut ((*(gsi_ctx)).scratch).word0)) as *mut __anon_rec_8aec22c6d3f6), gsihal_read_reg_n((((36 as i32)) as u32), ((*(gsi_ctx)).per).ee));
                __anon_rec_f9cded972df7::__bf_set_generic_ee_cmd_return_code(((__anon_rec_8aec22c6d3f6::__fld_ptr_s((((&raw mut ((*(gsi_ctx)).scratch).word0)) as *mut __anon_rec_8aec22c6d3f6))) as *mut __anon_rec_f9cded972df7), (0 as u32));
                gsihal_write_reg_n((((36 as i32)) as u32), ((*(gsi_ctx)).per).ee, __anon_rec_8aec22c6d3f6::__fld_get_val((((&raw mut ((*(gsi_ctx)).scratch).word0)) as *const __anon_rec_8aec22c6d3f6)));
                { let __lp = ((&raw mut ((*(gsi_ctx)).gen_ee_cmd_dbg).flow_ctrl_channel)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                (cmd).opcode = op;
                (cmd).virt_chan_idx = chan_idx;
                (cmd).ee = ee;
                (cmd).prmy_scnd_fc = prmy_scnd_fc;
                gsihal_write_reg_n_fields((((118 as i32)) as u32), ((*(gsi_ctx)).per).ee, (((((&raw mut (cmd))) as *mut gsihal_reg_gsi_ee_generic_cmd)) as *const core::ffi::c_void));
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: wait_again
            1 => {
                fc_pending = ((gsihal_read_reg_n((((138 as i32)) as u32), ((((((ep_id).wrapping_mul((20 as i32)))).wrapping_add((7 as i32)))) as u32))) & ((((524288 as i32)) as u32)));
                res = ((wait_for_completion_timeout((((&raw mut (*(gsi_ctx)).gen_ee_cmd_compl)) as *mut completion), msecs_to_jiffies((((3000 as i32)) as u32)))) as i32);
                if ((res) == ((0 as i32))) {
                    {
                        { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d chan_idx=%u ee=%u timed out\n\0".as_ptr()) as *const u8), ((b"gsi_flow_control_ee\0".as_ptr()) as *const u8), (5270 as i32), chan_idx, ee);
 };
                        if !(gsi_ctx).is_null() {
                            {
                                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d chan_idx=%u ee=%u timed out\n\0".as_ptr()) as *const u8), ((b"gsi_flow_control_ee\0".as_ptr()) as *const u8), (5270 as i32), chan_idx, ee);
                                }
                            }
                            {
                                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d chan_idx=%u ee=%u timed out\n\0".as_ptr()) as *const u8), ((b"gsi_flow_control_ee\0".as_ptr()) as *const u8), (5270 as i32), chan_idx, ee);
                                }
                            }
                        }
                    }
                    if ((((((op) == ((((3 as i32)) as u32)))) && (((wait_due_pending) < ((5 as i32)))))) && ((fc_pending) != 0)) {
                        { let __old = wait_due_pending; let __nv = (__old).wrapping_add(1); wait_due_pending = __nv; __old };
                        __kforge_lbl = 1; continue '__kforge_sm;
                    }
                    {
                        { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d GSI_EE_n_CNTXT_GLOB_IRQ_EN_OFFS = 0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_flow_control_ee\0".as_ptr()) as *const u8), (5278 as i32), gsihal_read_reg_n((((4 as i32)) as u32), ((*(gsi_ctx)).per).ee));
 };
                        if !(gsi_ctx).is_null() {
                            {
                                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d GSI_EE_n_CNTXT_GLOB_IRQ_EN_OFFS = 0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_flow_control_ee\0".as_ptr()) as *const u8), (5278 as i32), gsihal_read_reg_n((((4 as i32)) as u32), ((*(gsi_ctx)).per).ee));
                                }
                            }
                            {
                                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d GSI_EE_n_CNTXT_GLOB_IRQ_EN_OFFS = 0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_flow_control_ee\0".as_ptr()) as *const u8), (5278 as i32), gsihal_read_reg_n((((4 as i32)) as u32), ((*(gsi_ctx)).per).ee));
                                }
                            }
                        }
                    }
                    {
                        { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d GSI_EE_n_CNTXT_GLOB_IRQ_STTS_OFFS IRQ type = 0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_flow_control_ee\0".as_ptr()) as *const u8), (5280 as i32), gsihal_read_reg_n((((13 as i32)) as u32), ((*(gsi_ctx)).per).ee));
 };
                        if !(gsi_ctx).is_null() {
                            {
                                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d GSI_EE_n_CNTXT_GLOB_IRQ_STTS_OFFS IRQ type = 0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_flow_control_ee\0".as_ptr()) as *const u8), (5280 as i32), gsihal_read_reg_n((((13 as i32)) as u32), ((*(gsi_ctx)).per).ee));
                                }
                            }
                            {
                                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d GSI_EE_n_CNTXT_GLOB_IRQ_STTS_OFFS IRQ type = 0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_flow_control_ee\0".as_ptr()) as *const u8), (5280 as i32), gsihal_read_reg_n((((13 as i32)) as u32), ((*(gsi_ctx)).per).ee));
                                }
                            }
                        }
                    }
                }
                __anon_rec_8aec22c6d3f6::__fld_set_val((((&raw mut ((*(gsi_ctx)).scratch).word0)) as *mut __anon_rec_8aec22c6d3f6), gsihal_read_reg_n((((36 as i32)) as u32), ((*(gsi_ctx)).per).ee));
                {
                    {  };
                    if !(gsi_ctx).is_null() {
                        {
                            if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                                ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d Flow control command response GENERIC_CMD_RESPONSE_CODE = %u, val = %u\n\0".as_ptr()) as *const u8), ((b"gsi_flow_control_ee\0".as_ptr()) as *const u8), (5289 as i32), ((__anon_rec_f9cded972df7::__bf_get_generic_ee_cmd_return_code(((__anon_rec_8aec22c6d3f6::__fld_ptr_s((((&raw mut ((*(gsi_ctx)).scratch).word0)) as *mut __anon_rec_8aec22c6d3f6))) as *const __anon_rec_f9cded972df7))) as i32), __anon_rec_8aec22c6d3f6::__fld_get_val((((&raw mut ((*(gsi_ctx)).scratch).word0)) as *const __anon_rec_8aec22c6d3f6)));
                            }
                        }
                        {
                            if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                                ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d Flow control command response GENERIC_CMD_RESPONSE_CODE = %u, val = %u\n\0".as_ptr()) as *const u8), ((b"gsi_flow_control_ee\0".as_ptr()) as *const u8), (5289 as i32), ((__anon_rec_f9cded972df7::__bf_get_generic_ee_cmd_return_code(((__anon_rec_8aec22c6d3f6::__fld_ptr_s((((&raw mut ((*(gsi_ctx)).scratch).word0)) as *mut __anon_rec_8aec22c6d3f6))) as *const __anon_rec_f9cded972df7))) as i32), __anon_rec_8aec22c6d3f6::__fld_get_val((((&raw mut ((*(gsi_ctx)).scratch).word0)) as *const __anon_rec_8aec22c6d3f6)));
                            }
                        }
                    }
                }
                if ((((__anon_rec_f9cded972df7::__bf_get_generic_ee_cmd_return_code(((__anon_rec_8aec22c6d3f6::__fld_ptr_s((((&raw mut ((*(gsi_ctx)).scratch).word0)) as *mut __anon_rec_8aec22c6d3f6))) as *const __anon_rec_f9cded972df7))) as i32)) == ((2 as i32))) {
                    {
                        {  };
                        if !(gsi_ctx).is_null() {
                            {
                                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d chan_idx=%u ee=%u not in correct state\n\0".as_ptr()) as *const u8), ((b"gsi_flow_control_ee\0".as_ptr()) as *const u8), (5294 as i32), chan_idx, ee);
                                }
                            }
                            {
                                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d chan_idx=%u ee=%u not in correct state\n\0".as_ptr()) as *const u8), ((b"gsi_flow_control_ee\0".as_ptr()) as *const u8), (5294 as i32), chan_idx, ee);
                                }
                            }
                        }
                    }
                    (*(code)) = (2 as i32);
                    res = ((4 as i32)).wrapping_neg();
                    __kforge_lbl = 2; continue '__kforge_sm;
                } else {
                    if ((((__anon_rec_f9cded972df7::__bf_get_generic_ee_cmd_return_code(((__anon_rec_8aec22c6d3f6::__fld_ptr_s((((&raw mut ((*(gsi_ctx)).scratch).word0)) as *mut __anon_rec_8aec22c6d3f6))) as *const __anon_rec_f9cded972df7))) as i32)) == ((4 as i32))) {
                        {
                            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d chan_idx=%u ee=%u not in correct state\n\0".as_ptr()) as *const u8), ((b"gsi_flow_control_ee\0".as_ptr()) as *const u8), (5301 as i32), chan_idx, ee);
 };
                            if !(gsi_ctx).is_null() {
                                {
                                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d chan_idx=%u ee=%u not in correct state\n\0".as_ptr()) as *const u8), ((b"gsi_flow_control_ee\0".as_ptr()) as *const u8), (5301 as i32), chan_idx, ee);
                                    }
                                }
                                {
                                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d chan_idx=%u ee=%u not in correct state\n\0".as_ptr()) as *const u8), ((b"gsi_flow_control_ee\0".as_ptr()) as *const u8), (5301 as i32), chan_idx, ee);
                                    }
                                }
                            }
                        }
                        {
                            __kabi_asm_gsim_gsi_44();
                            {
                                {
                                }
                                core::hint::unreachable_unchecked();
                            }
                        }
                    } else {
                        if ((((__anon_rec_f9cded972df7::__bf_get_generic_ee_cmd_return_code(((__anon_rec_8aec22c6d3f6::__fld_ptr_s((((&raw mut ((*(gsi_ctx)).scratch).word0)) as *mut __anon_rec_8aec22c6d3f6))) as *const __anon_rec_f9cded972df7))) as i32)) == ((5 as i32))) {
                            {
                                { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d Channel ID = %u ee = %u not allocated\n\0".as_ptr()) as *const u8), ((b"gsi_flow_control_ee\0".as_ptr()) as *const u8), (5305 as i32), chan_idx, ee);
 };
                                if !(gsi_ctx).is_null() {
                                    {
                                        if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                                            ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d Channel ID = %u ee = %u not allocated\n\0".as_ptr()) as *const u8), ((b"gsi_flow_control_ee\0".as_ptr()) as *const u8), (5305 as i32), chan_idx, ee);
                                        }
                                    }
                                    {
                                        if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                                            ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d Channel ID = %u ee = %u not allocated\n\0".as_ptr()) as *const u8), ((b"gsi_flow_control_ee\0".as_ptr()) as *const u8), (5305 as i32), chan_idx, ee);
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                if ((((__anon_rec_f9cded972df7::__bf_get_generic_ee_cmd_return_code(((__anon_rec_8aec22c6d3f6::__fld_ptr_s((((&raw mut ((*(gsi_ctx)).scratch).word0)) as *mut __anon_rec_8aec22c6d3f6))) as *const __anon_rec_f9cded972df7))) as i32)) == ((0 as i32))) {
                    {
                        { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d No response received\n\0".as_ptr()) as *const u8), ((b"gsi_flow_control_ee\0".as_ptr()) as *const u8), (5309 as i32));
 };
                        if !(gsi_ctx).is_null() {
                            {
                                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d No response received\n\0".as_ptr()) as *const u8), ((b"gsi_flow_control_ee\0".as_ptr()) as *const u8), (5309 as i32));
                                }
                            }
                            {
                                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d No response received\n\0".as_ptr()) as *const u8), ((b"gsi_flow_control_ee\0".as_ptr()) as *const u8), (5309 as i32));
                                }
                            }
                        }
                    }
                    res = ((1 as i32)).wrapping_neg();
                    {
                        __kabi_asm_gsim_gsi_45();
                        {
                            {
                            }
                            core::hint::unreachable_unchecked();
                        }
                    }
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                (*(code)) = ((__anon_rec_f9cded972df7::__bf_get_generic_ee_cmd_return_code(((__anon_rec_8aec22c6d3f6::__fld_ptr_s((((&raw mut ((*(gsi_ctx)).scratch).word0)) as *mut __anon_rec_8aec22c6d3f6))) as *const __anon_rec_f9cded972df7))) as i32);
                res = (0 as i32);
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: free_lock
            2 => {
                __gsi_config_glob_irq(((((*(gsi_ctx)).per).ee) as i32), gsihal_get_glob_irq_en_gp_int1_mask(), (0 as u32));
                mutex_unlock((((&raw mut (*(gsi_ctx)).mlock)) as *mut mutex));
                return res;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 5326
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsi_query_flow_control_state_ee(mut chan_idx: u32, mut ee: u32, mut prmy_scnd_fc: bool, mut code: *mut i32) -> i32 {
    let mut cmd: gsihal_reg_gsi_ee_generic_cmd = core::mem::zeroed::<gsihal_reg_gsi_ee_generic_cmd>();
    let mut op: u32 = 0 as u32;
    let mut res: i32 = 0 as i32;
    '__lbl_free_lock: {
        op = (((5 as i32)) as u32);
        if (!(!(gsi_ctx).is_null())) {
            { {
}
_printk(((b"\x013%s:%d gsi context not allocated\n\0".as_ptr()) as *const u8), ((b"gsi_query_flow_control_state_ee\0".as_ptr()) as *const u8), (5334 as i32)) };
            return ((8 as i32)).wrapping_neg();
        }
        if ((((chan_idx) >= ((*(gsi_ctx)).max_ch))) || ((!(!(code).is_null())))) {
            {
                { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d bad params chan_idx=%d\n\0".as_ptr()) as *const u8), ((b"gsi_query_flow_control_state_ee\0".as_ptr()) as *const u8), (5339 as i32), chan_idx);
 };
                if !(gsi_ctx).is_null() {
                    {
                        if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d bad params chan_idx=%d\n\0".as_ptr()) as *const u8), ((b"gsi_query_flow_control_state_ee\0".as_ptr()) as *const u8), (5339 as i32), chan_idx);
                        }
                    }
                    {
                        if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d bad params chan_idx=%d\n\0".as_ptr()) as *const u8), ((b"gsi_query_flow_control_state_ee\0".as_ptr()) as *const u8), (5339 as i32), chan_idx);
                        }
                    }
                }
            }
            return ((6 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*(gsi_ctx)).mlock)) as *mut mutex));
        __gsi_config_glob_irq(((((*(gsi_ctx)).per).ee) as i32), gsihal_get_glob_irq_en_gp_int1_mask(), (((!((0 as i32)))) as u32));
        reinit_completion((((&raw mut (*(gsi_ctx)).gen_ee_cmd_compl)) as *mut completion));
        __anon_rec_8aec22c6d3f6::__fld_set_val((((&raw mut ((*(gsi_ctx)).scratch).word0)) as *mut __anon_rec_8aec22c6d3f6), gsihal_read_reg_n((((36 as i32)) as u32), ((*(gsi_ctx)).per).ee));
        __anon_rec_f9cded972df7::__bf_set_generic_ee_cmd_return_code(((__anon_rec_8aec22c6d3f6::__fld_ptr_s((((&raw mut ((*(gsi_ctx)).scratch).word0)) as *mut __anon_rec_8aec22c6d3f6))) as *mut __anon_rec_f9cded972df7), (0 as u32));
        gsihal_write_reg_n((((36 as i32)) as u32), ((*(gsi_ctx)).per).ee, __anon_rec_8aec22c6d3f6::__fld_get_val((((&raw mut ((*(gsi_ctx)).scratch).word0)) as *const __anon_rec_8aec22c6d3f6)));
        { let __lp = ((&raw mut ((*(gsi_ctx)).gen_ee_cmd_dbg).flow_ctrl_channel)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        (cmd).opcode = op;
        (cmd).virt_chan_idx = chan_idx;
        (cmd).ee = ee;
        (cmd).prmy_scnd_fc = prmy_scnd_fc;
        gsihal_write_reg_n_fields((((118 as i32)) as u32), ((*(gsi_ctx)).per).ee, (((((&raw mut (cmd))) as *mut gsihal_reg_gsi_ee_generic_cmd)) as *const core::ffi::c_void));
        res = ((wait_for_completion_timeout((((&raw mut (*(gsi_ctx)).gen_ee_cmd_compl)) as *mut completion), msecs_to_jiffies((((1500 as i32)) as u32)))) as i32);
        if ((res) == ((0 as i32))) {
            {
                { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d chan_idx=%u ee=%u timed out\n\0".as_ptr()) as *const u8), ((b"gsi_query_flow_control_state_ee\0".as_ptr()) as *const u8), (5366 as i32), chan_idx, ee);
 };
                if !(gsi_ctx).is_null() {
                    {
                        if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d chan_idx=%u ee=%u timed out\n\0".as_ptr()) as *const u8), ((b"gsi_query_flow_control_state_ee\0".as_ptr()) as *const u8), (5366 as i32), chan_idx, ee);
                        }
                    }
                    {
                        if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d chan_idx=%u ee=%u timed out\n\0".as_ptr()) as *const u8), ((b"gsi_query_flow_control_state_ee\0".as_ptr()) as *const u8), (5366 as i32), chan_idx, ee);
                        }
                    }
                }
            }
            res = ((11 as i32)).wrapping_neg();
            break '__lbl_free_lock;
        }
        __anon_rec_8aec22c6d3f6::__fld_set_val((((&raw mut ((*(gsi_ctx)).scratch).word0)) as *mut __anon_rec_8aec22c6d3f6), gsihal_read_reg_n((((36 as i32)) as u32), ((*(gsi_ctx)).per).ee));
        (*(code)) = ((__anon_rec_f9cded972df7::__bf_get_generic_ee_cmd_return_val(((__anon_rec_8aec22c6d3f6::__fld_ptr_s((((&raw mut ((*(gsi_ctx)).scratch).word0)) as *mut __anon_rec_8aec22c6d3f6))) as *const __anon_rec_f9cded972df7))) as i32);
        if prmy_scnd_fc {
            res = (if ((((__anon_rec_f9cded972df7::__bf_get_generic_ee_cmd_return_val(((__anon_rec_8aec22c6d3f6::__fld_ptr_s((((&raw mut ((*(gsi_ctx)).scratch).word0)) as *mut __anon_rec_8aec22c6d3f6))) as *const __anon_rec_f9cded972df7))) as i32)) == ((1 as i32))) { (0 as i32) } else { ((1 as i32)).wrapping_neg() });
        } else {
            res = (if ((((__anon_rec_f9cded972df7::__bf_get_generic_ee_cmd_return_val(((__anon_rec_8aec22c6d3f6::__fld_ptr_s((((&raw mut ((*(gsi_ctx)).scratch).word0)) as *mut __anon_rec_8aec22c6d3f6))) as *const __anon_rec_f9cded972df7))) as i32)) == ((0 as i32))) { (0 as i32) } else { ((1 as i32)).wrapping_neg() });
        }
    } // label: free_lock
    __gsi_config_glob_irq(((((*(gsi_ctx)).per).ee) as i32), gsihal_get_glob_irq_en_gp_int1_mask(), (0 as u32));
    mutex_unlock((((&raw mut (*(gsi_ctx)).mlock)) as *mut mutex));
    return res;
    0 as i32
}

// source line 5395
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsi_map_virtual_ch_to_per_ep(mut ee: u32, mut chan_num: u32, mut per_ep_index: u32) -> i32 {
    if (!(!(gsi_ctx).is_null())) {
        { {
}
_printk(((b"\x013%s:%d gsi context not allocated\n\0".as_ptr()) as *const u8), ((b"gsi_map_virtual_ch_to_per_ep\0".as_ptr()) as *const u8), (5398 as i32)) };
        return ((8 as i32)).wrapping_neg();
    }
    if (!(!((*(gsi_ctx)).base).is_null())) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d access to GSI HW has not been mapped\n\0".as_ptr()) as *const u8), ((b"gsi_map_virtual_ch_to_per_ep\0".as_ptr()) as *const u8), (5403 as i32));
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d access to GSI HW has not been mapped\n\0".as_ptr()) as *const u8), ((b"gsi_map_virtual_ch_to_per_ep\0".as_ptr()) as *const u8), (5403 as i32));
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d access to GSI HW has not been mapped\n\0".as_ptr()) as *const u8), ((b"gsi_map_virtual_ch_to_per_ep\0".as_ptr()) as *const u8), (5403 as i32));
                    }
                }
            }
        }
        return ((6 as i32)).wrapping_neg();
    }
    gsihal_write_reg_nk((((119 as i32)) as u32), ee, chan_num, per_ep_index);
    return (0 as i32);
}

// source line 5414
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsi_wdi3_write_evt_ring_db(mut evt_ring_hdl: u64, mut db_addr_low: u32, mut db_addr_high: u32) {
    if (!(!(gsi_ctx).is_null())) {
        { {
}
_printk(((b"\x013%s:%d gsi context not allocated\n\0".as_ptr()) as *const u8), ((b"gsi_wdi3_write_evt_ring_db\0".as_ptr()) as *const u8), (5418 as i32)) };
        return;
    }
    if ((((*(gsi_ctx)).per).ver) >= ((((8 as i32)) as u32))) {
        gsihal_write_reg_nk((((42 as i32)) as u32), ((*(gsi_ctx)).per).ee, ((evt_ring_hdl) as u32), db_addr_low);
        gsihal_write_reg_nk((((43 as i32)) as u32), ((*(gsi_ctx)).per).ee, ((evt_ring_hdl) as u32), db_addr_high);
    } else {
        gsihal_write_reg_nk((((44 as i32)) as u32), ((*(gsi_ctx)).per).ee, ((evt_ring_hdl) as u32), db_addr_low);
        gsihal_write_reg_nk((((45 as i32)) as u32), ((*(gsi_ctx)).per).ee, ((evt_ring_hdl) as u32), db_addr_high);
    }
}

// source line 5438
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsi_get_refetch_reg(mut chan_hdl: u64, mut is_rp: bool) -> i32 {
    if is_rp {
        return ((gsihal_read_reg_nk((((120 as i32)) as u32), ((*(gsi_ctx)).per).ee, ((chan_hdl) as u32))) as i32);
    } else {
        return ((gsihal_read_reg_nk((((121 as i32)) as u32), ((*(gsi_ctx)).per).ee, ((chan_hdl) as u32))) as i32);
    }
    0 as i32
}

// source line 5491
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsi_ntn3_client_stats_get(mut ep_id: u32, mut scratch_id: i32, mut chan_hdl: u32) -> i32 {
    match ((scratch_id) as i128) {
        -1 => '__kf_sw_1: {
            return ((gsihal_read_reg_n((((138 as i32)) as u32), { let __a: u32 = (((((((8 as i32)) as u32)).wrapping_mul(((((ep_id).wrapping_mul((((10 as i32)) as u32)))).wrapping_add((((9 as i32)) as u32)))))).wrapping_add((((4 as i32)) as u32))); let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })) as i32);
        },
        4 => '__kf_sw_1: {
            return ((((((gsihal_read_reg_nk((((60 as i32)) as u32), ((*(gsi_ctx)).per).ee, chan_hdl)) >> (((18 as i32)) as u32))) & ((((1 as i32)) as u32)))) as i32);
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            return ((gsihal_read_reg_nk((((61 as i32)) as u32), ((*(gsi_ctx)).per).ee, chan_hdl)) as i32);
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            return ((gsihal_read_reg_nk((((62 as i32)) as u32), ((*(gsi_ctx)).per).ee, chan_hdl)) as i32);
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            return ((gsihal_read_reg_nk((((63 as i32)) as u32), ((*(gsi_ctx)).per).ee, chan_hdl)) as i32);
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            return ((gsihal_read_reg_nk((((64 as i32)) as u32), ((*(gsi_ctx)).per).ee, chan_hdl)) as i32);
            break '__kf_sw_1;
        },
        9 => '__kf_sw_1: {
            return ((gsihal_read_reg_nk((((65 as i32)) as u32), ((*(gsi_ctx)).per).ee, chan_hdl)) as i32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d invalid scratch id %d\n\0".as_ptr()) as *const u8), ((b"gsi_ntn3_client_stats_get\0".as_ptr()) as *const u8), (5517 as i32), scratch_id);
 };
                if !(gsi_ctx).is_null() {
                    {
                        if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d invalid scratch id %d\n\0".as_ptr()) as *const u8), ((b"gsi_ntn3_client_stats_get\0".as_ptr()) as *const u8), (5517 as i32), scratch_id);
                        }
                    }
                    {
                        if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d invalid scratch id %d\n\0".as_ptr()) as *const u8), ((b"gsi_ntn3_client_stats_get\0".as_ptr()) as *const u8), (5517 as i32), scratch_id);
                        }
                    }
                }
            }
            return (0 as i32);
        },
    }
    return (0 as i32);
}

// source line 5524
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsi_get_drop_stats(mut ep_id: u64, mut scratch_id: i32, mut chan_hdl: u64) -> i32 {
    let mut rx_status: u16 = 0 as u16;
    let mut rdm_err: u16 = 0 as u16;
    let mut val: u32 = 0 as u32;
    if ((((*(gsi_ctx)).per).ver) >= ((((10 as i32)) as u32))) {
        match ((scratch_id) as i128) {
            5 => '__kf_sw_1: {
                return ((((gsihal_read_reg_nk((((61 as i32)) as u32), ((*(gsi_ctx)).per).ee, ((chan_hdl) as u32))) & ((((65535 as i32)) as u32)))) as i32);
                break '__kf_sw_1;
            },
            6 => '__kf_sw_1: {
                return ((((gsihal_read_reg_nk((((62 as i32)) as u32), ((*(gsi_ctx)).per).ee, ((chan_hdl) as u32))) & ((4294967295 as u32)))) as i32);
                break '__kf_sw_1;
            },
            7 => '__kf_sw_1: {
                val = gsihal_read_reg_nk((((63 as i32)) as u32), ((*(gsi_ctx)).per).ee, ((chan_hdl) as u32));
                rx_status = ((((val) & ((((8191 as i32)) as u32)))) as u16);
                rdm_err = ((((((val) & ((((536805376 as i32)) as u32)))) >> (((16 as i32)) as u32))) as u16);
                return ((((rx_status) as i32)).wrapping_add(((rdm_err) as i32)));
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                {
                    { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d invalid scratch id %d\n\0".as_ptr()) as *const u8), ((b"gsi_get_drop_stats\0".as_ptr()) as *const u8), (5565 as i32), scratch_id);
 };
                    if !(gsi_ctx).is_null() {
                        {
                            if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                                ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d invalid scratch id %d\n\0".as_ptr()) as *const u8), ((b"gsi_get_drop_stats\0".as_ptr()) as *const u8), (5565 as i32), scratch_id);
                            }
                        }
                        {
                            if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                                ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d invalid scratch id %d\n\0".as_ptr()) as *const u8), ((b"gsi_get_drop_stats\0".as_ptr()) as *const u8), (5565 as i32), scratch_id);
                            }
                        }
                    }
                }
                return (0 as i32);
            },
        }
    } else {
        if ((scratch_id) == ((5 as i32))) {
            return ((((gsihal_read_reg_n((((138 as i32)) as u32), ((((((ep_id).wrapping_mul((((12 as i32)) as u64)))).wrapping_add((((7 as i32)) as u64)))) as u32))) & ((((65535 as i32)) as u32)))) as i32);
        }
    }
    return (0 as i32);
}

// source line 5592
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsi_get_wp(mut chan_hdl: u64) -> i32 {
    return ((gsihal_read_reg_nk((((68 as i32)) as u32), ((*(gsi_ctx)).per).ee, ((chan_hdl) as u32))) as i32);
}

// source line 5599
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsi_wdi3_dump_register(mut chan_hdl: u64) {
    let mut val: u32 = 0 as u32;
    if (!(!(gsi_ctx).is_null())) {
        { {
}
_printk(((b"\x013%s:%d gsi context not allocated\n\0".as_ptr()) as *const u8), ((b"gsi_wdi3_dump_register\0".as_ptr()) as *const u8), (5604 as i32)) };
        return;
    }
    {
        {  };
        if !(gsi_ctx).is_null() {
            {
                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d reg dump ch id %ld\n\0".as_ptr()) as *const u8), ((b"gsi_wdi3_dump_register\0".as_ptr()) as *const u8), (5607 as i32), chan_hdl);
                }
            }
            {
                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d reg dump ch id %ld\n\0".as_ptr()) as *const u8), ((b"gsi_wdi3_dump_register\0".as_ptr()) as *const u8), (5607 as i32), chan_hdl);
                }
            }
        }
    }
    val = gsihal_read_reg_nk((((8 as i32)) as u32), ((*(gsi_ctx)).per).ee, ((chan_hdl) as u32));
    {
        {  };
        if !(gsi_ctx).is_null() {
            {
                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d GSI_EE_n_GSI_CH_k_CNTXT_0 0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_wdi3_dump_register\0".as_ptr()) as *const u8), (5610 as i32), val);
                }
            }
            {
                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d GSI_EE_n_GSI_CH_k_CNTXT_0 0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_wdi3_dump_register\0".as_ptr()) as *const u8), (5610 as i32), val);
                }
            }
        }
    }
    val = gsihal_read_reg_nk((((52 as i32)) as u32), ((*(gsi_ctx)).per).ee, ((chan_hdl) as u32));
    {
        {  };
        if !(gsi_ctx).is_null() {
            {
                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d GSI_EE_n_GSI_CH_k_CNTXT_1 0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_wdi3_dump_register\0".as_ptr()) as *const u8), (5613 as i32), val);
                }
            }
            {
                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d GSI_EE_n_GSI_CH_k_CNTXT_1 0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_wdi3_dump_register\0".as_ptr()) as *const u8), (5613 as i32), val);
                }
            }
        }
    }
    val = gsihal_read_reg_nk((((53 as i32)) as u32), ((*(gsi_ctx)).per).ee, ((chan_hdl) as u32));
    {
        {  };
        if !(gsi_ctx).is_null() {
            {
                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d GSI_EE_n_GSI_CH_k_CNTXT_2 0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_wdi3_dump_register\0".as_ptr()) as *const u8), (5616 as i32), val);
                }
            }
            {
                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d GSI_EE_n_GSI_CH_k_CNTXT_2 0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_wdi3_dump_register\0".as_ptr()) as *const u8), (5616 as i32), val);
                }
            }
        }
    }
    val = gsihal_read_reg_nk((((54 as i32)) as u32), ((*(gsi_ctx)).per).ee, ((chan_hdl) as u32));
    {
        {  };
        if !(gsi_ctx).is_null() {
            {
                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d GSI_EE_n_GSI_CH_k_CNTXT_3 0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_wdi3_dump_register\0".as_ptr()) as *const u8), (5619 as i32), val);
                }
            }
            {
                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d GSI_EE_n_GSI_CH_k_CNTXT_3 0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_wdi3_dump_register\0".as_ptr()) as *const u8), (5619 as i32), val);
                }
            }
        }
    }
    val = gsihal_read_reg_nk((((66 as i32)) as u32), ((*(gsi_ctx)).per).ee, ((chan_hdl) as u32));
    {
        {  };
        if !(gsi_ctx).is_null() {
            {
                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d GSI_EE_n_GSI_CH_k_CNTXT_4 0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_wdi3_dump_register\0".as_ptr()) as *const u8), (5622 as i32), val);
                }
            }
            {
                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d GSI_EE_n_GSI_CH_k_CNTXT_4 0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_wdi3_dump_register\0".as_ptr()) as *const u8), (5622 as i32), val);
                }
            }
        }
    }
    val = gsihal_read_reg_nk((((67 as i32)) as u32), ((*(gsi_ctx)).per).ee, ((chan_hdl) as u32));
    {
        {  };
        if !(gsi_ctx).is_null() {
            {
                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d GSI_EE_n_GSI_CH_k_CNTXT_5 0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_wdi3_dump_register\0".as_ptr()) as *const u8), (5625 as i32), val);
                }
            }
            {
                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d GSI_EE_n_GSI_CH_k_CNTXT_5 0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_wdi3_dump_register\0".as_ptr()) as *const u8), (5625 as i32), val);
                }
            }
        }
    }
    val = gsihal_read_reg_nk((((68 as i32)) as u32), ((*(gsi_ctx)).per).ee, ((chan_hdl) as u32));
    {
        {  };
        if !(gsi_ctx).is_null() {
            {
                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d GSI_EE_n_GSI_CH_k_CNTXT_6 0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_wdi3_dump_register\0".as_ptr()) as *const u8), (5628 as i32), val);
                }
            }
            {
                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d GSI_EE_n_GSI_CH_k_CNTXT_6 0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_wdi3_dump_register\0".as_ptr()) as *const u8), (5628 as i32), val);
                }
            }
        }
    }
    val = gsihal_read_reg_nk((((69 as i32)) as u32), ((*(gsi_ctx)).per).ee, ((chan_hdl) as u32));
    {
        {  };
        if !(gsi_ctx).is_null() {
            {
                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d GSI_EE_n_GSI_CH_k_CNTXT_7 0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_wdi3_dump_register\0".as_ptr()) as *const u8), (5631 as i32), val);
                }
            }
            {
                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d GSI_EE_n_GSI_CH_k_CNTXT_7 0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_wdi3_dump_register\0".as_ptr()) as *const u8), (5631 as i32), val);
                }
            }
        }
    }
    val = gsihal_read_reg_nk((((120 as i32)) as u32), ((*(gsi_ctx)).per).ee, ((chan_hdl) as u32));
    {
        {  };
        if !(gsi_ctx).is_null() {
            {
                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d GSI_EE_n_GSI_CH_k_RE_FETCH_READ_PTR 0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_wdi3_dump_register\0".as_ptr()) as *const u8), (5635 as i32), val);
                }
            }
            {
                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d GSI_EE_n_GSI_CH_k_RE_FETCH_READ_PTR 0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_wdi3_dump_register\0".as_ptr()) as *const u8), (5635 as i32), val);
                }
            }
        }
    }
    val = gsihal_read_reg_nk((((121 as i32)) as u32), ((*(gsi_ctx)).per).ee, ((chan_hdl) as u32));
    {
        {  };
        if !(gsi_ctx).is_null() {
            {
                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d GSI_EE_n_GSI_CH_k_RE_FETCH_WRITE_PTR 0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_wdi3_dump_register\0".as_ptr()) as *const u8), (5638 as i32), val);
                }
            }
            {
                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d GSI_EE_n_GSI_CH_k_RE_FETCH_WRITE_PTR 0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_wdi3_dump_register\0".as_ptr()) as *const u8), (5638 as i32), val);
                }
            }
        }
    }
    val = gsihal_read_reg_nk((((51 as i32)) as u32), ((*(gsi_ctx)).per).ee, ((chan_hdl) as u32));
    {
        {  };
        if !(gsi_ctx).is_null() {
            {
                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d GSI_EE_n_GSI_CH_k_QOS 0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_wdi3_dump_register\0".as_ptr()) as *const u8), (5641 as i32), val);
                }
            }
            {
                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d GSI_EE_n_GSI_CH_k_QOS 0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_wdi3_dump_register\0".as_ptr()) as *const u8), (5641 as i32), val);
                }
            }
        }
    }
    val = gsihal_read_reg_nk((((56 as i32)) as u32), ((*(gsi_ctx)).per).ee, ((chan_hdl) as u32));
    {
        {  };
        if !(gsi_ctx).is_null() {
            {
                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d GSI_EE_n_GSI_CH_k_SCRATCH_0 0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_wdi3_dump_register\0".as_ptr()) as *const u8), (5644 as i32), val);
                }
            }
            {
                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d GSI_EE_n_GSI_CH_k_SCRATCH_0 0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_wdi3_dump_register\0".as_ptr()) as *const u8), (5644 as i32), val);
                }
            }
        }
    }
    val = gsihal_read_reg_nk((((57 as i32)) as u32), ((*(gsi_ctx)).per).ee, ((chan_hdl) as u32));
    {
        {  };
        if !(gsi_ctx).is_null() {
            {
                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d GSI_EE_n_GSI_CH_k_SCRATCH_1 0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_wdi3_dump_register\0".as_ptr()) as *const u8), (5647 as i32), val);
                }
            }
            {
                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d GSI_EE_n_GSI_CH_k_SCRATCH_1 0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_wdi3_dump_register\0".as_ptr()) as *const u8), (5647 as i32), val);
                }
            }
        }
    }
    val = gsihal_read_reg_nk((((58 as i32)) as u32), ((*(gsi_ctx)).per).ee, ((chan_hdl) as u32));
    {
        {  };
        if !(gsi_ctx).is_null() {
            {
                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d GSI_EE_n_GSI_CH_k_SCRATCH_2 0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_wdi3_dump_register\0".as_ptr()) as *const u8), (5650 as i32), val);
                }
            }
            {
                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d GSI_EE_n_GSI_CH_k_SCRATCH_2 0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_wdi3_dump_register\0".as_ptr()) as *const u8), (5650 as i32), val);
                }
            }
        }
    }
    val = gsihal_read_reg_nk((((59 as i32)) as u32), ((*(gsi_ctx)).per).ee, ((chan_hdl) as u32));
    {
        {  };
        if !(gsi_ctx).is_null() {
            {
                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d GSI_EE_n_GSI_CH_k_SCRATCH_3 0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_wdi3_dump_register\0".as_ptr()) as *const u8), (5653 as i32), val);
                }
            }
            {
                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d GSI_EE_n_GSI_CH_k_SCRATCH_3 0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_wdi3_dump_register\0".as_ptr()) as *const u8), (5653 as i32), val);
                }
            }
        }
    }
}

// source line 5657
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsi_query_msi_addr(mut chan_hdl: u64, mut addr: *mut u64) -> i32 {
    if (!(!(gsi_ctx).is_null())) {
        { {
}
_printk(((b"\x013%s:%d gsi context not allocated\n\0".as_ptr()) as *const u8), ((b"gsi_query_msi_addr\0".as_ptr()) as *const u8), (5660 as i32)) };
        return ((8 as i32)).wrapping_neg();
    }
    if ((chan_hdl) >= ((((*(gsi_ctx)).max_ch) as u64))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d bad params chan_hdl=%lu\n\0".as_ptr()) as *const u8), ((b"gsi_query_msi_addr\0".as_ptr()) as *const u8), (5665 as i32), chan_hdl);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d bad params chan_hdl=%lu\n\0".as_ptr()) as *const u8), ((b"gsi_query_msi_addr\0".as_ptr()) as *const u8), (5665 as i32), chan_hdl);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d bad params chan_hdl=%lu\n\0".as_ptr()) as *const u8), ((b"gsi_query_msi_addr\0".as_ptr()) as *const u8), (5665 as i32), chan_hdl);
                    }
                }
            }
        }
        return ((6 as i32)).wrapping_neg();
    }
    if ((((*((((&raw mut (*(gsi_ctx)).chan)) as *mut gsi_chan_ctx)).wrapping_offset((chan_hdl) as isize))).state) == ((0 as u32))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d bad state %d\n\0".as_ptr()) as *const u8), ((b"gsi_query_msi_addr\0".as_ptr()) as *const u8), (5671 as i32), ((*((((&raw mut (*(gsi_ctx)).chan)) as *mut gsi_chan_ctx)).wrapping_offset((chan_hdl) as isize))).state);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d bad state %d\n\0".as_ptr()) as *const u8), ((b"gsi_query_msi_addr\0".as_ptr()) as *const u8), (5671 as i32), ((*((((&raw mut (*(gsi_ctx)).chan)) as *mut gsi_chan_ctx)).wrapping_offset((chan_hdl) as isize))).state);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d bad state %d\n\0".as_ptr()) as *const u8), ((b"gsi_query_msi_addr\0".as_ptr()) as *const u8), (5671 as i32), ((*((((&raw mut (*(gsi_ctx)).chan)) as *mut gsi_chan_ctx)).wrapping_offset((chan_hdl) as isize))).state);
                    }
                }
            }
        }
        return ((7 as i32)).wrapping_neg();
    }
    (*(addr)) = ((((*(gsi_ctx)).per).phys_addr).wrapping_add(((gsihal_get_reg_nk_ofst((((70 as i32)) as u32), ((*(gsi_ctx)).per).ee, ((chan_hdl) as u32))) as u64)));
    return (0 as i32);
}

// source line 5683
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsi_query_device_msi_addr(mut addr: *mut u64) -> i32 {
    if (!(!(gsi_ctx).is_null())) {
        { {
}
_printk(((b"\x013%s:%d gsi context not allocated\n\0".as_ptr()) as *const u8), ((b"gsi_query_device_msi_addr\0".as_ptr()) as *const u8), (5686 as i32)) };
        return ((8 as i32)).wrapping_neg();
    }
    if (*(gsi_ctx)).msi_addr_set {
        (*(addr)) = (*(gsi_ctx)).msi_addr;
    } else {
        (*(addr)) = (0 as u64);
    }
    {
        {  };
        if !(gsi_ctx).is_null() {
            {
                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d Device MSI Addr: 0x%llx\0".as_ptr()) as *const u8), ((b"gsi_query_device_msi_addr\0".as_ptr()) as *const u8), (5695 as i32), (*(addr)));
                }
            }
            {
                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d Device MSI Addr: 0x%llx\0".as_ptr()) as *const u8), ((b"gsi_query_device_msi_addr\0".as_ptr()) as *const u8), (5695 as i32), (*(addr)));
                }
            }
        }
    }
    return (0 as i32);
}

// source line 5701
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsi_read_event_ring_wp(mut evtr_id: i32, mut ee: i32) -> u64 {
    let mut wp: u64 = ((gsihal_read_reg_nk((((73 as i32)) as u32), ((ee) as u32), ((evtr_id) as u32))) as u64);
    { let __old = wp; let __nv = (__old | (((((gsihal_read_reg_nk((((74 as i32)) as u32), ((ee) as u32), ((evtr_id) as u32))) as u64)) << (((32 as i32)) as u32)))); wp = __nv; __nv };
    return wp;
}

// source line 5714
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsi_read_event_ring_bp(mut evt_hdl: i32) -> u64 {
    return (((*((((&raw mut (*(gsi_ctx)).evtr)) as *mut gsi_evt_ctx)).wrapping_offset((evt_hdl) as isize))).ring).base;
}

// source line 5720
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsi_get_evt_ring_rp(mut evt_hdl: i32) -> u64 {
    return (((((*((((&raw mut (*(gsi_ctx)).evtr)) as *mut gsi_evt_ctx)).wrapping_offset((evt_hdl) as isize))).props).gsi_read_event_ring_rp).unwrap_unchecked())((((&raw mut ((*((((&raw mut (*(gsi_ctx)).evtr)) as *mut gsi_evt_ctx)).wrapping_offset((evt_hdl) as isize))).props)) as *mut gsi_evt_ring_props), ((evt_hdl) as u8), ((((*(gsi_ctx)).per).ee) as i32));
}

// source line 5727
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsi_read_chan_ring_rp(mut chan_id: i32, mut ee: i32) -> u64 {
    let mut rp: u64 = ((gsihal_read_reg_nk((((66 as i32)) as u32), ((ee) as u32), ((chan_id) as u32))) as u64);
    { let __old = rp; let __nv = (__old | (((((gsihal_read_reg_nk((((67 as i32)) as u32), ((ee) as u32), ((chan_id) as u32))) as u64)) << (((32 as i32)) as u32)))); rp = __nv; __nv };
    return rp;
}

// source line 5740
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsi_read_chan_ring_wp(mut chan_id: i32, mut ee: i32) -> u64 {
    let mut wp: u64 = ((gsihal_read_reg_nk((((68 as i32)) as u32), ((ee) as u32), ((chan_id) as u32))) as u64);
    { let __old = wp; let __nv = (__old | (((((gsihal_read_reg_nk((((69 as i32)) as u32), ((ee) as u32), ((chan_id) as u32))) as u64)) << (((32 as i32)) as u32)))); wp = __nv; __nv };
    return wp;
}

// source line 5753
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsi_read_chan_ring_bp(mut chan_hdl: i32) -> u64 {
    return (((*((((&raw mut (*(gsi_ctx)).chan)) as *mut gsi_chan_ctx)).wrapping_offset((chan_hdl) as isize))).ring).base;
}

// source line 5759
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsi_read_chan_ring_re_fetch_wp(mut chan_id: i32, mut ee: i32) -> u64 {
    let mut wp: u64 = ((gsihal_read_reg_nk((((121 as i32)) as u32), ((ee) as u32), ((chan_id) as u32))) as u64);
    return wp;
}

// source line 5770
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsi_get_outstanding_buffers(mut ep_idx: i32) -> u32 {
    let mut outstanding_buffers: u32 = (0 as u32);
    outstanding_buffers = gsihal_read_reg_n((((138 as i32)) as u32), ((((((ep_idx).wrapping_mul((20 as i32)))).wrapping_add((19 as i32)))) as u32));
    return outstanding_buffers;
}

// source line 5781
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsi_get_chan_prot_type(mut chan_hdl: i32) -> u32 {
    return (((*((((&raw mut (*(gsi_ctx)).chan)) as *mut gsi_chan_ctx)).wrapping_offset((chan_hdl) as isize))).props).prot;
}

// source line 5787
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsi_get_chan_state(mut chan_hdl: i32) -> u32 {
    return ((*((((&raw mut (*(gsi_ctx)).chan)) as *mut gsi_chan_ctx)).wrapping_offset((chan_hdl) as isize))).state;
}

// source line 5793
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsi_get_chan_poll_mode(mut chan_hdl: i32) -> i32 {
    return atomic_read((((((&raw mut ((*((((&raw mut (*(gsi_ctx)).chan)) as *mut gsi_chan_ctx)).wrapping_offset((chan_hdl) as isize))).poll_mode)) as *mut atomic_t)) as *const atomic_t));
}

// source line 5799
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsi_get_ring_len(mut chan_hdl: i32) -> u32 {
    return (((*((((&raw mut (*(gsi_ctx)).chan)) as *mut gsi_chan_ctx)).wrapping_offset((chan_hdl) as isize))).ring).len;
}

// source line 5805
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsi_get_chan_props_db_in_bytes(mut chan_hdl: i32) -> u8 {
    return (((*((((&raw mut (*(gsi_ctx)).chan)) as *mut gsi_chan_ctx)).wrapping_offset((chan_hdl) as isize))).props).db_in_bytes;
}

// source line 5811
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsi_get_peripheral_ee() -> i32 {
    return ((((*(gsi_ctx)).per).ee) as i32);
}

// source line 5817
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsi_get_chan_stop_stm(mut chan_id: i32, mut ee: i32) -> u32 {
    let mut ch_scratch: u32 = gsihal_read_reg_nk((((60 as i32)) as u32), ((ee) as u32), ((chan_id) as u32));
    return ((((ch_scratch) & ((4026531840 as u32)))) >> (((24 as i32)) as u32));
}

// source line 5826
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsi_get_evt_ring_re_size(mut evt_hdl: i32) -> u32 {
    return (((*((((&raw mut (*(gsi_ctx)).evtr)) as *mut gsi_evt_ctx)).wrapping_offset((evt_hdl) as isize))).props).re_size;
}

// source line 5832
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsi_get_evt_ring_len(mut evt_hdl: i32) -> u32 {
    return (((*((((&raw mut (*(gsi_ctx)).evtr)) as *mut gsi_evt_ctx)).wrapping_offset((evt_hdl) as isize))).ring).len;
}

// source line 5838
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsi_update_almst_empty_thrshold(mut chan_hdl: u64, mut threshold: u16) {
    gsihal_write_reg_nk((((147 as i32)) as u32), ((*(gsi_ctx)).per).ee, ((chan_hdl) as u32), ((threshold) as u32));
}

// source line 5845
unsafe extern "C" fn __gsi_update_mhi_channel_scratch(mut chan_hdl: u64, mut mscr: gsi_mhi_channel_scratch) -> gsi_channel_scratch {
    let mut scr: gsi_channel_scratch = core::mem::zeroed::<gsi_channel_scratch>();
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (scr).data)) as *mut __anon_rec_0dca295237c2)).word1)) as *mut u32, gsihal_read_reg_nk((((56 as i32)) as u32), ((*(gsi_ctx)).per).ee, ((chan_hdl) as u32)));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (scr).data)) as *mut __anon_rec_0dca295237c2)).word2)) as *mut u32, gsihal_read_reg_nk((((57 as i32)) as u32), ((*(gsi_ctx)).per).ee, ((chan_hdl) as u32)));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (scr).data)) as *mut __anon_rec_0dca295237c2)).word3)) as *mut u32, gsihal_read_reg_nk((((58 as i32)) as u32), ((*(gsi_ctx)).per).ee, ((chan_hdl) as u32)));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (scr).data)) as *mut __anon_rec_0dca295237c2)).word4)) as *mut u32, gsihal_read_reg_nk((((59 as i32)) as u32), ((*(gsi_ctx)).per).ee, ((chan_hdl) as u32)));
    gsi_mhi_channel_scratch::__bf_set_polling_mode((((&raw mut (scr).mhi)) as *mut gsi_mhi_channel_scratch), gsi_mhi_channel_scratch::__bf_get_polling_mode((((&raw mut (mscr))) as *const gsi_mhi_channel_scratch)));
    if ((((*(gsi_ctx)).per).ver) < ((((6 as i32)) as u32))) {
        gsi_mhi_channel_scratch::__bf_set_max_outstanding_tre((((&raw mut (scr).mhi)) as *mut gsi_mhi_channel_scratch), gsi_mhi_channel_scratch::__bf_get_max_outstanding_tre((((&raw mut (mscr))) as *const gsi_mhi_channel_scratch)));
        gsi_mhi_channel_scratch::__bf_set_outstanding_threshold((((&raw mut (scr).mhi)) as *mut gsi_mhi_channel_scratch), gsi_mhi_channel_scratch::__bf_get_outstanding_threshold((((&raw mut (mscr))) as *const gsi_mhi_channel_scratch)));
    }
    gsihal_write_reg_nk((((56 as i32)) as u32), ((*(gsi_ctx)).per).ee, ((chan_hdl) as u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (scr).data)) as *mut __anon_rec_0dca295237c2)).word1)) as *const u32));
    gsihal_write_reg_nk((((57 as i32)) as u32), ((*(gsi_ctx)).per).ee, ((chan_hdl) as u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (scr).data)) as *mut __anon_rec_0dca295237c2)).word2)) as *const u32));
    gsihal_write_reg_nk((((58 as i32)) as u32), ((*(gsi_ctx)).per).ee, ((chan_hdl) as u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (scr).data)) as *mut __anon_rec_0dca295237c2)).word3)) as *const u32));
    gsihal_write_reg_nk((((59 as i32)) as u32), ((*(gsi_ctx)).per).ee, ((chan_hdl) as u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (scr).data)) as *mut __anon_rec_0dca295237c2)).word4)) as *const u32));
    return scr;
}

// source line 5891
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsi_get_hw_profiling_stats(mut stats: *mut gsi_hw_profiling_data) -> i32 {
    if ((stats) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut gsi_hw_profiling_data))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d bad parms NULL stats == NULL\n\0".as_ptr()) as *const u8), ((b"gsi_get_hw_profiling_stats\0".as_ptr()) as *const u8), (5894 as i32));
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d bad parms NULL stats == NULL\n\0".as_ptr()) as *const u8), ((b"gsi_get_hw_profiling_stats\0".as_ptr()) as *const u8), (5894 as i32));
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d bad parms NULL stats == NULL\n\0".as_ptr()) as *const u8), ((b"gsi_get_hw_profiling_stats\0".as_ptr()) as *const u8), (5894 as i32));
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    (*(stats)).bp_cnt = ((((gsihal_read_reg((((139 as i32)) as u32))) as u64)).wrapping_add(((((gsihal_read_reg((((140 as i32)) as u32))) as u64)) << (((32 as i32)) as u32))));
    (*(stats)).bp_and_pending_cnt = ((((gsihal_read_reg((((141 as i32)) as u32))) as u64)).wrapping_add(((((gsihal_read_reg((((142 as i32)) as u32))) as u64)) << (((32 as i32)) as u32))));
    (*(stats)).mcs_busy_cnt = ((((gsihal_read_reg((((143 as i32)) as u32))) as u64)).wrapping_add(((((gsihal_read_reg((((144 as i32)) as u32))) as u64)) << (((32 as i32)) as u32))));
    (*(stats)).mcs_idle_cnt = ((((gsihal_read_reg((((145 as i32)) as u32))) as u64)).wrapping_add(((((gsihal_read_reg((((146 as i32)) as u32))) as u64)) << (((32 as i32)) as u32))));
    return (0 as i32);
}

// source line 5925
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsi_get_fw_version(mut ver: *mut gsi_fw_version) -> i32 {
    let mut raw: u32 = (0 as u32);
    if ((ver) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut gsi_fw_version))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d bad parms: ver == NULL\n\0".as_ptr()) as *const u8), ((b"gsi_get_fw_version\0".as_ptr()) as *const u8), (5930 as i32));
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d bad parms: ver == NULL\n\0".as_ptr()) as *const u8), ((b"gsi_get_fw_version\0".as_ptr()) as *const u8), (5930 as i32));
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d bad parms: ver == NULL\n\0".as_ptr()) as *const u8), ((b"gsi_get_fw_version\0".as_ptr()) as *const u8), (5930 as i32));
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if ((((*(gsi_ctx)).per).ver) < ((((10 as i32)) as u32))) {
        raw = gsihal_read_reg_n((((122 as i32)) as u32), (0 as u32));
    } else {
        raw = gsihal_read_reg_n((((122 as i32)) as u32), (((64 as i32)) as u32));
    }
    (*(ver)).hw = ((((raw) & ((((64512 as i32)) as u32)))) >> (((10 as i32)) as u32));
    (*(ver)).flavor = ((((raw) & ((((896 as i32)) as u32)))) >> (((7 as i32)) as u32));
    (*(ver)).fw = ((raw) & ((((127 as i32)) as u32)));
    return (0 as i32);
}

// source line 5952
unsafe extern "C" fn qcom_va_md_gsi_notif_handler(mut this: *mut notifier_block, mut event: u64, mut ptr: *mut core::ffi::c_void) -> i32 {
    let mut entry: va_md_entry = core::mem::zeroed::<va_md_entry>();
    sized_strscpy((((&raw mut (entry).owner)) as *mut u8), ((b"gsi_mini\0".as_ptr()) as *const u8), (32 as u64));
    (entry).vaddr = ((gsi_ctx) as u64);
    (entry).size = (((27640u64)) as u32);
    qcom_va_md_add_region((((&raw mut (entry))) as *mut va_md_entry));
    return (1 as i32);
}

// source line 5970
unsafe extern "C" fn msm_gsi_probe(mut __loc_pdev: *mut platform_device) -> i32 {
    let mut dev: *mut device = (((&raw mut (*(__loc_pdev)).dev)) as *mut device);
    let mut result: i32 = 0 as i32;
    (0 as i32);
    gsi_ctx = ((devm_kzalloc(dev, (27640u64), (3264 as u32))) as *mut gsi_ctx);
    if (!(!(gsi_ctx).is_null())) {
        { {
}
_dev_err(((dev) as *const device), ((b"failed to allocated gsi context\n\0".as_ptr()) as *const u8));
 };
        return ((12 as i32)).wrapping_neg();
    }
    (*(gsi_ctx)).ipc_logbuf = ipc_log_context_create((50 as i32), ((b"gsi\0".as_ptr()) as *const u8), (((65536 as i32)) as u32));
    if (((*(gsi_ctx)).ipc_logbuf) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) {
        { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d failed to create IPC log, continue...\n\0".as_ptr()) as *const u8), ((b"msm_gsi_probe\0".as_ptr()) as *const u8), (5985 as i32));
 };
        if !(gsi_ctx).is_null() {
            {
                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d failed to create IPC log, continue...\n\0".as_ptr()) as *const u8), ((b"msm_gsi_probe\0".as_ptr()) as *const u8), (5985 as i32));
                }
            }
            {
                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d failed to create IPC log, continue...\n\0".as_ptr()) as *const u8), ((b"msm_gsi_probe\0".as_ptr()) as *const u8), (5985 as i32));
                }
            }
        }
    }
    result = of_property_read_u32(((((*(__loc_pdev)).dev).of_node) as *const device_node), ((b"qcom,num-msi\0".as_ptr()) as *const u8), (((&raw mut ((*(gsi_ctx)).msi).num)) as *mut u32));
    if (result) != 0 {
        { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d No MSIs configured\n\0".as_ptr()) as *const u8), ((b"msm_gsi_probe\0".as_ptr()) as *const u8), (5990 as i32));
 };
        if !(gsi_ctx).is_null() {
            {
                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d No MSIs configured\n\0".as_ptr()) as *const u8), ((b"msm_gsi_probe\0".as_ptr()) as *const u8), (5990 as i32));
                }
            }
            {
                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d No MSIs configured\n\0".as_ptr()) as *const u8), ((b"msm_gsi_probe\0".as_ptr()) as *const u8), (5990 as i32));
                }
            }
        }
    } else {
        if ((((*(gsi_ctx)).msi).num) > ((((2 as i32)) as u32))) {
            {
                { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d Num MSIs %u larger than max %u, normalizing\n\0".as_ptr()) as *const u8), ((b"msm_gsi_probe\0".as_ptr()) as *const u8), (5995 as i32), ((*(gsi_ctx)).msi).num, (2 as i32));
 };
                if !(gsi_ctx).is_null() {
                    {
                        if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d Num MSIs %u larger than max %u, normalizing\n\0".as_ptr()) as *const u8), ((b"msm_gsi_probe\0".as_ptr()) as *const u8), (5995 as i32), ((*(gsi_ctx)).msi).num, (2 as i32));
                        }
                    }
                    {
                        if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d Num MSIs %u larger than max %u, normalizing\n\0".as_ptr()) as *const u8), ((b"msm_gsi_probe\0".as_ptr()) as *const u8), (5995 as i32), ((*(gsi_ctx)).msi).num, (2 as i32));
                        }
                    }
                }
            }
            ((*(gsi_ctx)).msi).num = (((2 as i32)) as u32);
        } else {
            {  };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d Num MSIs=%u\n\0".as_ptr()) as *const u8), ((b"msm_gsi_probe\0".as_ptr()) as *const u8), (5997 as i32), ((*(gsi_ctx)).msi).num);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d Num MSIs=%u\n\0".as_ptr()) as *const u8), ((b"msm_gsi_probe\0".as_ptr()) as *const u8), (5997 as i32), ((*(gsi_ctx)).msi).num);
                    }
                }
            }
        }
    }
    (*(gsi_ctx)).dev = dev;
    init_completion((((&raw mut (*(gsi_ctx)).gen_ee_cmd_compl)) as *mut completion));
    gsi_debugfs_init();
    result = qcom_va_md_register(((b"gsi_mini\0".as_ptr()) as *const u8), (((&raw mut (qcom_va_md_gsi_notif_blk))) as *mut notifier_block));
    if (result) != 0 {
        { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d gsi mini qcom_va_md_register failed = %d\n\0".as_ptr()) as *const u8), ((b"msm_gsi_probe\0".as_ptr()) as *const u8), (6008 as i32), result);
 };
        if !(gsi_ctx).is_null() {
            {
                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d gsi mini qcom_va_md_register failed = %d\n\0".as_ptr()) as *const u8), ((b"msm_gsi_probe\0".as_ptr()) as *const u8), (6008 as i32), result);
                }
            }
            {
                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d gsi mini qcom_va_md_register failed = %d\n\0".as_ptr()) as *const u8), ((b"msm_gsi_probe\0".as_ptr()) as *const u8), (6008 as i32), result);
                }
            }
        }
    } else {
        {  };
        if !(gsi_ctx).is_null() {
            {
                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d gsi mini qcom_va_md_register success\n\0".as_ptr()) as *const u8), ((b"msm_gsi_probe\0".as_ptr()) as *const u8), (6010 as i32));
                }
            }
            {
                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d gsi mini qcom_va_md_register success\n\0".as_ptr()) as *const u8), ((b"msm_gsi_probe\0".as_ptr()) as *const u8), (6010 as i32));
                }
            }
        }
    }
    return (0 as i32);
}

// source line 6029
#[unsafe(no_mangle)]
#[unsafe(link_section = ".init.text")]
unsafe extern "C" fn gsi_init() -> i32 {
    let mut ret: i32 = 0 as i32;
    '__lbl_out: {
        (0 as i32);
        ret = __platform_driver_register((((&raw mut (msm_gsi_driver))) as *mut platform_driver), (((&raw mut (__this_module))) as *mut module), ((b"gsim\0".as_ptr()) as *const u8));
        if ((ret) < ((0 as i32))) {
            break '__lbl_out;
        }
        if running_emulation {
            pdev = platform_device_register_simple(((b"gsi\0".as_ptr()) as *const u8), ((1 as i32)).wrapping_neg(), (core::ptr::null_mut::<core::ffi::c_void>() as *const resource), (0 as u32));
            if __kforge_is_err(((pdev) as *const core::ffi::c_void)) {
                ret = ((__kforge_ptr_err(((pdev) as *const core::ffi::c_void))) as i32);
                platform_driver_unregister((((&raw mut (msm_gsi_driver))) as *mut platform_driver));
                break '__lbl_out;
            }
        }
    } // label: out
    return ret;
    0 as i32
}

// source line 6056
#[unsafe(no_mangle)]
#[unsafe(link_section = ".exit.text")]
unsafe extern "C" fn gsi_exit() {
    if (((((running_emulation) as i32)) != 0) && (!(pdev).is_null())) {
        platform_device_unregister(pdev);
    }
    platform_driver_unregister((((&raw mut (msm_gsi_driver))) as *mut platform_driver));
}

