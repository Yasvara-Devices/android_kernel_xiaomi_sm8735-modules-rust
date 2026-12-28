// ===========================================================================
// LAYER 1: Module Core Logic — wlan_cfg
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/wlan_cfg/wlan_cfg.c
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
    pub static tx_ring_mask_msi: [u8; 18] = unsafe { { let mut __init: [u8; 18] = core::mem::zeroed();
__init[0] = (((1 as u64)) as u8);
__init[1] = (((16 as u64)) as u8);
__init[2] = (((4 as u64)) as u8);
__init[3] = (((32 as u64)) as u8);
__init[4] = (((64 as u64)) as u8);
__init } };
    pub static rx_ring_mask_msi: [u8; 18] = unsafe { { let mut __init: [u8; 18] = core::mem::zeroed();
__init[5] = (((1 as i32)) as u8);
__init[6] = (((2 as i32)) as u8);
__init[7] = (((4 as i32)) as u8);
__init[8] = (((8 as i32)) as u8);
__init[9] = (((16 as i32)) as u8);
__init[10] = (((32 as i32)) as u8);
__init[11] = (((64 as i32)) as u8);
__init[12] = (((128 as i32)) as u8);
__init } };
    pub static rxdma2host_ring_mask_msi: [u8; 18] = unsafe { { let mut __init: [u8; 18] = core::mem::zeroed();
__init[17] = (((1 as i32)) as u8);
__init } };
    pub static rx_mon_ring_mask_msi: [u8; 18] = unsafe { { let mut __init: [u8; 18] = core::mem::zeroed();
__init[5] = (((1 as i32)) as u8);
__init } };
    pub static host2rxdma_ring_mask_msi: [u8; 18] = unsafe { { let mut __init: [u8; 18] = core::mem::zeroed();
__init[0] = (0 as u8);
__init } };
    pub static host2rxdma_mon_ring_mask_msi: [u8; 18] = unsafe { { let mut __init: [u8; 18] = core::mem::zeroed();
__init[0] = (0 as u8);
__init } };
    pub static rxdma2host_mon_ring_mask_msi: [u8; 18] = unsafe { { let mut __init: [u8; 18] = core::mem::zeroed();
__init[0] = (0 as u8);
__init } };
    pub static rx_err_ring_mask_msi: [u8; 18] = unsafe { { let mut __init: [u8; 18] = core::mem::zeroed();
__init[14] = (((1 as i32)) as u8);
__init } };
    pub static rx_wbm_rel_ring_mask_msi: [u8; 18] = unsafe { { let mut __init: [u8; 18] = core::mem::zeroed();
__init[14] = (((1 as i32)) as u8);
__init } };
    pub static reo_status_ring_mask_msi: [u8; 18] = unsafe { { let mut __init: [u8; 18] = core::mem::zeroed();
__init[13] = (((1 as i32)) as u8);
__init } };
    pub static rx_ring_near_full_irq_1_mask_msi: [u8; 18] = unsafe { { let mut __init: [u8; 18] = core::mem::zeroed();
__init[0] = (0 as u8);
__init } };
    pub static rx_ring_near_full_irq_2_mask_msi: [u8; 18] = unsafe { { let mut __init: [u8; 18] = core::mem::zeroed();
__init[0] = (0 as u8);
__init } };
    pub static tx_ring_near_full_irq_mask_msi: [u8; 18] = unsafe { { let mut __init: [u8; 18] = core::mem::zeroed();
__init[0] = (0 as u8);
__init } };
    pub static tx_mon_ring_mask_msi: [u8; 18] = unsafe { { let mut __init: [u8; 18] = core::mem::zeroed();
__init[0] = (0 as u8);
__init } };
    #[unsafe(no_mangle)]
    pub static mut g_wlan_srng_cfg: [wlan_srng_cfg; 28] = [unsafe { core::mem::zeroed() }; 28];
    #[unsafe(no_mangle)]
    pub static mut wlan_srng_reo_cfg: wlan_srng_cfg = unsafe { { let mut __init: wlan_srng_cfg = core::mem::zeroed();
__init.timer_threshold = (((512 as i32)) as u32);
__init.batch_count_threshold = (0 as u32);
__init.low_threshold = (0 as u32);
__init } };
    #[unsafe(no_mangle)]
    pub static mut wlan_srng_wbm_release_cfg: wlan_srng_cfg = unsafe { { let mut __init: wlan_srng_cfg = core::mem::zeroed();
__init.timer_threshold = (((64 as i32)) as u32);
__init.batch_count_threshold = (0 as u32);
__init.low_threshold = (0 as u32);
__init } };
    #[unsafe(no_mangle)]
    pub static mut wlan_srng_rxdma_buf_cfg: wlan_srng_cfg = unsafe { { let mut __init: wlan_srng_cfg = core::mem::zeroed();
__init.timer_threshold = (((512 as i32)) as u32);
__init.batch_count_threshold = (0 as u32);
__init.low_threshold = (((512 as i32)) as u32);
__init } };
    #[unsafe(no_mangle)]
    pub static mut wlan_srng_rxdma_monitor_buf_cfg: wlan_srng_cfg = unsafe { { let mut __init: wlan_srng_cfg = core::mem::zeroed();
__init.timer_threshold = (((512 as i32)) as u32);
__init.batch_count_threshold = (0 as u32);
__init.low_threshold = (((512 as i32)) as u32);
__init } };
    #[unsafe(no_mangle)]
    pub static mut wlan_srng_rxdma_monitor_status_cfg: wlan_srng_cfg = unsafe { { let mut __init: wlan_srng_cfg = core::mem::zeroed();
__init.timer_threshold = (((512 as i32)) as u32);
__init.batch_count_threshold = (((1 as i32)) as u32);
__init.low_threshold = (((128 as i32)) as u32);
__init } };
    #[unsafe(no_mangle)]
    pub static mut wlan_srng_tx_monitor_buf_cfg: wlan_srng_cfg = unsafe { { let mut __init: wlan_srng_cfg = core::mem::zeroed();
__init.timer_threshold = (((8 as i32)) as u32);
__init.batch_count_threshold = (0 as u32);
__init.low_threshold = (((1024 as i32)) as u32);
__init } };
    #[unsafe(no_mangle)]
    pub static mut wlan_srng_rx_err_cfg: wlan_srng_cfg = unsafe { { let mut __init: wlan_srng_cfg = core::mem::zeroed();
__init.timer_threshold = (((512 as i32)) as u32);
__init.batch_count_threshold = (((1 as i32)) as u32);
__init.low_threshold = (0 as u32);
__init } };
    #[unsafe(no_mangle)]
    pub static mut wlan_srng_default_cfg: wlan_srng_cfg = unsafe { { let mut __init: wlan_srng_cfg = core::mem::zeroed();
__init.timer_threshold = (((8 as i32)) as u32);
__init.batch_count_threshold = (((1 as i32)) as u32);
__init.low_threshold = (0 as u32);
__init } };
    #[unsafe(no_mangle)]
    pub static mut wlan_src_srng_default_cfg: wlan_srng_cfg = unsafe { { let mut __init: wlan_srng_cfg = core::mem::zeroed();
__init.timer_threshold = (0 as u32);
__init.batch_count_threshold = (0 as u32);
__init.low_threshold = (0 as u32);
__init } };
    pub static rx_fst_toeplitz_key: [u8; 40] = unsafe { { let mut __init: [u8; 40] = core::mem::zeroed();
__init[0] = (((109 as i32)) as u8);
__init[1] = (((90 as i32)) as u8);
__init[2] = (((86 as i32)) as u8);
__init[3] = (((218 as i32)) as u8);
__init[4] = (((37 as i32)) as u8);
__init[5] = (((91 as i32)) as u8);
__init[6] = (((14 as i32)) as u8);
__init[7] = (((194 as i32)) as u8);
__init[8] = (((65 as i32)) as u8);
__init[9] = (((103 as i32)) as u8);
__init[10] = (((37 as i32)) as u8);
__init[11] = (((61 as i32)) as u8);
__init[12] = (((67 as i32)) as u8);
__init[13] = (((163 as i32)) as u8);
__init[14] = (((143 as i32)) as u8);
__init[15] = (((176 as i32)) as u8);
__init[16] = (((208 as i32)) as u8);
__init[17] = (((202 as i32)) as u8);
__init[18] = (((43 as i32)) as u8);
__init[19] = (((203 as i32)) as u8);
__init[20] = (((174 as i32)) as u8);
__init[21] = (((123 as i32)) as u8);
__init[22] = (((48 as i32)) as u8);
__init[23] = (((180 as i32)) as u8);
__init[24] = (((119 as i32)) as u8);
__init[25] = (((203 as i32)) as u8);
__init[26] = (((45 as i32)) as u8);
__init[27] = (((163 as i32)) as u8);
__init[28] = (((128 as i32)) as u8);
__init[29] = (((48 as i32)) as u8);
__init[30] = (((242 as i32)) as u8);
__init[31] = (((12 as i32)) as u8);
__init[32] = (((106 as i32)) as u8);
__init[33] = (((66 as i32)) as u8);
__init[34] = (((183 as i32)) as u8);
__init[35] = (((59 as i32)) as u8);
__init[36] = (((190 as i32)) as u8);
__init[37] = (((172 as i32)) as u8);
__init[38] = (((1 as i32)) as u8);
__init[39] = (((250 as i32)) as u8);
__init } };
}
use __globals::tx_ring_mask_msi;
use __globals::rx_ring_mask_msi;
use __globals::rxdma2host_ring_mask_msi;
use __globals::rx_mon_ring_mask_msi;
use __globals::host2rxdma_ring_mask_msi;
use __globals::host2rxdma_mon_ring_mask_msi;
use __globals::rxdma2host_mon_ring_mask_msi;
use __globals::rx_err_ring_mask_msi;
use __globals::rx_wbm_rel_ring_mask_msi;
use __globals::reo_status_ring_mask_msi;
use __globals::rx_ring_near_full_irq_1_mask_msi;
use __globals::rx_ring_near_full_irq_2_mask_msi;
use __globals::tx_ring_near_full_irq_mask_msi;
use __globals::tx_mon_ring_mask_msi;
pub use __globals::g_wlan_srng_cfg;
pub use __globals::wlan_srng_reo_cfg;
pub use __globals::wlan_srng_wbm_release_cfg;
pub use __globals::wlan_srng_rxdma_buf_cfg;
pub use __globals::wlan_srng_rxdma_monitor_buf_cfg;
pub use __globals::wlan_srng_rxdma_monitor_status_cfg;
pub use __globals::wlan_srng_tx_monitor_buf_cfg;
pub use __globals::wlan_srng_rx_err_cfg;
pub use __globals::wlan_srng_default_cfg;
pub use __globals::wlan_src_srng_default_cfg;
use __globals::rx_fst_toeplitz_key;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_cfg_get_sawf_stats_config: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_cfg_get_sawf_stats_config ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_cfg_get_dp_proto_stats: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_cfg_get_dp_proto_stats ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_cfg_set_mon_delayed_replenish_entries: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_cfg_set_mon_delayed_replenish_entries ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_cfg_get_max_ast_idx: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_cfg_get_max_ast_idx ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_cfg_get_hw_mac_idx: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_cfg_get_hw_mac_idx ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_cfg_get_pdev_idx: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_cfg_get_pdev_idx ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_cfg_per_pdev_lmac_ring: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_cfg_per_pdev_lmac_ring ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_cfg_rx_buffer_size: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_cfg_rx_buffer_size ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_cfg_get_dma_mon_buf_ring_size: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_cfg_get_dma_mon_buf_ring_size ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_cfg_get_dma_rx_mon_dest_ring_size: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_cfg_get_dma_rx_mon_dest_ring_size ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_cfg_get_dma_tx_mon_dest_ring_size: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_cfg_get_dma_tx_mon_dest_ring_size ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_cfg_get_dma_mon_stat_ring_size: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_cfg_get_dma_mon_stat_ring_size ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_cfg_get_dma_sw2rxdma_link_ring_size: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_cfg_get_dma_sw2rxdma_link_ring_size ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_cfg_get_dma_mon_desc_ring_size: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_cfg_get_dma_mon_desc_ring_size ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_cfg_get_num_mac_rings: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_cfg_get_num_mac_rings ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_cfg_get_dp_soc_rx_sw_desc_weight: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_cfg_get_dp_soc_rx_sw_desc_weight ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_cfg_is_rx_flow_tag_enabled: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_cfg_is_rx_flow_tag_enabled ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_cfg_is_rx_mon_protocol_flow_tag_enabled: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_cfg_is_rx_mon_protocol_flow_tag_enabled ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_cfg_set_peer_link_stats: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_cfg_set_peer_link_stats ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_cfg_is_peer_link_stats_enabled: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_cfg_is_peer_link_stats_enabled ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_cfg_is_delay_mon_replenish: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_cfg_is_delay_mon_replenish ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_cfg_get_dp_soc_rx_mon_buf_ring_size: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_cfg_get_dp_soc_rx_mon_buf_ring_size ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_cfg_get_dp_soc_tx_mon_buf_ring_size: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_cfg_get_dp_soc_tx_mon_buf_ring_size ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_cfg_get_host2txmon_ring_mask: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_cfg_get_host2txmon_ring_mask ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_cfg_set_host2txmon_ring_mask: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_cfg_set_host2txmon_ring_mask ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_cfg_get_txmon_hw_support: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_cfg_get_txmon_hw_support ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_cfg_get_txmon_sw_peer_filtering: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_cfg_get_txmon_sw_peer_filtering ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_cfg_get_txmon_disable_hw_filter: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_cfg_get_txmon_disable_hw_filter ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_cfg_get_dp_soc_tx_mon_ring_fill_level: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_cfg_get_dp_soc_tx_mon_ring_fill_level ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_cfg_get_rx_mon_wq_threshold: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_cfg_get_rx_mon_wq_threshold ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_cfg_get_rx_mon_wq_depth: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_cfg_get_rx_mon_wq_depth ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_cfg_get_rxmon_mgmt_linearization: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_cfg_get_rxmon_mgmt_linearization ; .previous");

// source line 172
#[inline(always)]
unsafe extern "C" fn wlan_cfg_get_tx_ring_int_mask(mut cfg_ctx: *mut wlan_cfg_dp_soc_ctxt) -> *const u8 {
    return (((((((&raw const (tx_ring_mask_msi))) as *const u8)).wrapping_offset(((0 as i32)) as isize))) as *const u8);
}

// source line 210
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_intr_idx_from_rx_ring_id(mut rx_ring_id: u8) -> i32 {
    return ((((rx_ring_id) as i32)).wrapping_add((5 as i32)));
}

// source line 3438
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_set_srng_cfg(mut wlan_cfg: *mut *mut wlan_srng_cfg) {
    (*((((&raw mut (g_wlan_srng_cfg))) as *mut wlan_srng_cfg)).wrapping_offset(((0 as i32)) as isize)) = wlan_srng_reo_cfg;
    (*((((&raw mut (g_wlan_srng_cfg))) as *mut wlan_srng_cfg)).wrapping_offset(((13 as i32)) as isize)) = wlan_srng_wbm_release_cfg;
    (*((((&raw mut (g_wlan_srng_cfg))) as *mut wlan_srng_cfg)).wrapping_offset(((1 as i32)) as isize)) = wlan_srng_rx_err_cfg;
    (*((((&raw mut (g_wlan_srng_cfg))) as *mut wlan_srng_cfg)).wrapping_offset(((2 as i32)) as isize)) = wlan_src_srng_default_cfg;
    (*((((&raw mut (g_wlan_srng_cfg))) as *mut wlan_srng_cfg)).wrapping_offset(((3 as i32)) as isize)) = wlan_src_srng_default_cfg;
    (*((((&raw mut (g_wlan_srng_cfg))) as *mut wlan_srng_cfg)).wrapping_offset(((4 as i32)) as isize)) = wlan_srng_default_cfg;
    (*((((&raw mut (g_wlan_srng_cfg))) as *mut wlan_srng_cfg)).wrapping_offset(((5 as i32)) as isize)) = wlan_src_srng_default_cfg;
    (*((((&raw mut (g_wlan_srng_cfg))) as *mut wlan_srng_cfg)).wrapping_offset(((6 as i32)) as isize)) = wlan_src_srng_default_cfg;
    (*((((&raw mut (g_wlan_srng_cfg))) as *mut wlan_srng_cfg)).wrapping_offset(((7 as i32)) as isize)) = wlan_srng_default_cfg;
    (*((((&raw mut (g_wlan_srng_cfg))) as *mut wlan_srng_cfg)).wrapping_offset(((11 as i32)) as isize)) = wlan_src_srng_default_cfg;
    (*((((&raw mut (g_wlan_srng_cfg))) as *mut wlan_srng_cfg)).wrapping_offset(((12 as i32)) as isize)) = wlan_src_srng_default_cfg;
    (*((((&raw mut (g_wlan_srng_cfg))) as *mut wlan_srng_cfg)).wrapping_offset(((14 as i32)) as isize)) = wlan_srng_rxdma_buf_cfg;
    (*((((&raw mut (g_wlan_srng_cfg))) as *mut wlan_srng_cfg)).wrapping_offset(((15 as i32)) as isize)) = wlan_srng_default_cfg;
    (*((((&raw mut (g_wlan_srng_cfg))) as *mut wlan_srng_cfg)).wrapping_offset(((16 as i32)) as isize)) = wlan_srng_rxdma_monitor_buf_cfg;
    (*((((&raw mut (g_wlan_srng_cfg))) as *mut wlan_srng_cfg)).wrapping_offset(((17 as i32)) as isize)) = wlan_srng_rxdma_monitor_status_cfg;
    (*((((&raw mut (g_wlan_srng_cfg))) as *mut wlan_srng_cfg)).wrapping_offset(((18 as i32)) as isize)) = wlan_srng_default_cfg;
    (*((((&raw mut (g_wlan_srng_cfg))) as *mut wlan_srng_cfg)).wrapping_offset(((21 as i32)) as isize)) = wlan_srng_default_cfg;
    (*((((&raw mut (g_wlan_srng_cfg))) as *mut wlan_srng_cfg)).wrapping_offset(((22 as i32)) as isize)) = wlan_srng_default_cfg;
    (*((((&raw mut (g_wlan_srng_cfg))) as *mut wlan_srng_cfg)).wrapping_offset(((19 as i32)) as isize)) = wlan_srng_default_cfg;
    (*((((&raw mut (g_wlan_srng_cfg))) as *mut wlan_srng_cfg)).wrapping_offset(((20 as i32)) as isize)) = wlan_srng_default_cfg;
    (*((((&raw mut (g_wlan_srng_cfg))) as *mut wlan_srng_cfg)).wrapping_offset(((24 as i32)) as isize)) = wlan_srng_tx_monitor_buf_cfg;
    (*(wlan_cfg)) = (((&raw mut (g_wlan_srng_cfg))) as *mut wlan_srng_cfg);
}

// source line 3512
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_fill_interrupt_mask(mut wlan_cfg_ctx: *mut wlan_cfg_dp_soc_ctxt, mut num_dp_msi: i32, mut interrupt_mode: i32, mut is_monitor_mode: bool, mut ppeds_attached: bool, mut umac_reset_support: bool) {
    let mut i: i32 = (0 as i32);
    let mut tx_ring_intr_mask: *const u8 = wlan_cfg_get_tx_ring_int_mask(wlan_cfg_ctx);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((18 as i32)))) { break '__kf_loop_1; }
            (*((((&raw mut (*(wlan_cfg_ctx)).int_tx_ring_mask)) as *mut u8)).wrapping_offset((i) as isize)) = (*(tx_ring_intr_mask).wrapping_offset((i) as isize));
            if ((*((((&raw mut (*(wlan_cfg_ctx)).int_tx_ring_mask)) as *mut u8)).wrapping_offset((i) as isize))) != 0 {
                { let __lp = ((&raw mut (*(wlan_cfg_ctx)).tx_rings_grp_bitmap)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << ((i) as u32))) as u32))); *__lp = __nv; __nv };
            }
            (*((((&raw mut (*(wlan_cfg_ctx)).int_rx_mon_ring_mask)) as *mut u8)).wrapping_offset((i) as isize)) = (*((((&raw const (rx_mon_ring_mask_msi))) as *const u8)).wrapping_offset((i) as isize));
            (*((((&raw mut (*(wlan_cfg_ctx)).int_tx_mon_ring_mask)) as *mut u8)).wrapping_offset((i) as isize)) = (*((((&raw const (tx_mon_ring_mask_msi))) as *const u8)).wrapping_offset((i) as isize));
            (*((((&raw mut (*(wlan_cfg_ctx)).int_rx_err_ring_mask)) as *mut u8)).wrapping_offset((i) as isize)) = (*((((&raw const (rx_err_ring_mask_msi))) as *const u8)).wrapping_offset((i) as isize));
            (*((((&raw mut (*(wlan_cfg_ctx)).int_rx_wbm_rel_ring_mask)) as *mut u8)).wrapping_offset((i) as isize)) = (*((((&raw const (rx_wbm_rel_ring_mask_msi))) as *const u8)).wrapping_offset((i) as isize));
            (*((((&raw mut (*(wlan_cfg_ctx)).int_reo_status_ring_mask)) as *mut u8)).wrapping_offset((i) as isize)) = (*((((&raw const (reo_status_ring_mask_msi))) as *const u8)).wrapping_offset((i) as isize));
            if is_monitor_mode {
                (*((((&raw mut (*(wlan_cfg_ctx)).int_rx_ring_mask)) as *mut u8)).wrapping_offset((i) as isize)) = (0 as u8);
                if ((interrupt_mode) == ((2 as i32))) {
                    (*((((&raw mut (*(wlan_cfg_ctx)).int_rxdma2host_ring_mask)) as *mut u8)).wrapping_offset((i) as isize)) = (0 as u8);
                } else {
                    (*((((&raw mut (*(wlan_cfg_ctx)).int_rxdma2host_ring_mask)) as *mut u8)).wrapping_offset((i) as isize)) = (*((((&raw const (rxdma2host_ring_mask_msi))) as *const u8)).wrapping_offset((i) as isize));
                }
            } else {
                (*((((&raw mut (*(wlan_cfg_ctx)).int_rx_ring_mask)) as *mut u8)).wrapping_offset((i) as isize)) = (*((((&raw const (rx_ring_mask_msi))) as *const u8)).wrapping_offset((i) as isize));
                (*((((&raw mut (*(wlan_cfg_ctx)).int_rxdma2host_ring_mask)) as *mut u8)).wrapping_offset((i) as isize)) = (*((((&raw const (rxdma2host_ring_mask_msi))) as *const u8)).wrapping_offset((i) as isize));
            }
            (*((((&raw mut (*(wlan_cfg_ctx)).int_host2rxdma_ring_mask)) as *mut u8)).wrapping_offset((i) as isize)) = (*((((&raw const (host2rxdma_ring_mask_msi))) as *const u8)).wrapping_offset((i) as isize));
            (*((((&raw mut (*(wlan_cfg_ctx)).int_host2rxdma_mon_ring_mask)) as *mut u8)).wrapping_offset((i) as isize)) = (*((((&raw const (host2rxdma_mon_ring_mask_msi))) as *const u8)).wrapping_offset((i) as isize));
            (*((((&raw mut (*(wlan_cfg_ctx)).int_rxdma2host_mon_ring_mask)) as *mut u8)).wrapping_offset((i) as isize)) = (*((((&raw const (rxdma2host_mon_ring_mask_msi))) as *const u8)).wrapping_offset((i) as isize));
            (*((((&raw mut (*(wlan_cfg_ctx)).int_rx_ring_near_full_irq_1_mask)) as *mut u8)).wrapping_offset((i) as isize)) = (*((((&raw const (rx_ring_near_full_irq_1_mask_msi))) as *const u8)).wrapping_offset((i) as isize));
            (*((((&raw mut (*(wlan_cfg_ctx)).int_rx_ring_near_full_irq_2_mask)) as *mut u8)).wrapping_offset((i) as isize)) = (*((((&raw const (rx_ring_near_full_irq_2_mask_msi))) as *const u8)).wrapping_offset((i) as isize));
            (*((((&raw mut (*(wlan_cfg_ctx)).int_tx_ring_near_full_irq_mask)) as *mut u8)).wrapping_offset((i) as isize)) = (*((((&raw const (tx_ring_near_full_irq_mask_msi))) as *const u8)).wrapping_offset((i) as isize));
        }
    }
}

// source line 3713
unsafe extern "C" fn wlan_soc_dp_stats_max_window_attach(mut psoc: *mut cdp_ctrl_objmgr_psoc, mut wlan_cfg_ctx: *mut wlan_cfg_dp_soc_ctxt) {
}

// source line 3719
unsafe extern "C" fn wlan_soc_dp_stats_max_pkt_per_window_attach(mut psoc: *mut cdp_ctrl_objmgr_psoc, mut wlan_cfg_ctx: *mut wlan_cfg_dp_soc_ctxt) {
}

// source line 3804
#[inline(always)]
unsafe extern "C" fn wlan_soc_ipa_cfg_attach(mut psoc: *mut cdp_ctrl_objmgr_psoc, mut wlan_cfg_ctx: *mut wlan_cfg_dp_soc_ctxt) {
}

// source line 3812
unsafe extern "C" fn wlan_soc_hw_cc_cfg_attach(mut psoc: *mut cdp_ctrl_objmgr_psoc, mut wlan_cfg_ctx: *mut wlan_cfg_dp_soc_ctxt) {
    (*(wlan_cfg_ctx)).hw_cc_enabled = (*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_HW_CC_ENABLE_internal;
}

// source line 3876
#[inline(always)]
unsafe extern "C" fn wlan_soc_ppe_cfg_attach(mut psoc: *mut cdp_ctrl_objmgr_psoc, mut wlan_cfg_ctx: *mut wlan_cfg_dp_soc_ctxt) {
}

// source line 3923
#[inline(always)]
unsafe extern "C" fn wlan_multi_soc_mlo_cfg_attach(mut psoc: *mut cdp_ctrl_objmgr_psoc, mut wlan_cfg_ctx: *mut wlan_cfg_dp_soc_ctxt) {
}

// source line 3939
unsafe extern "C" fn wlan_soc_mlo_cfg_attach(mut psoc: *mut cdp_ctrl_objmgr_psoc, mut wlan_cfg_ctx: *mut wlan_cfg_dp_soc_ctxt) {
    wlan_multi_soc_mlo_cfg_attach(psoc, wlan_cfg_ctx);
}

// source line 3972
unsafe extern "C" fn wlan_soc_vdev_hw_stats_cfg_attach(mut psoc: *mut cdp_ctrl_objmgr_psoc, mut wlan_cfg_ctx: *mut wlan_cfg_dp_soc_ctxt) {
}

// source line 4008
unsafe extern "C" fn wlan_soc_tx_capt_cfg_attach(mut psoc: *mut cdp_ctrl_objmgr_psoc, mut wlan_cfg_ctx: *mut wlan_cfg_dp_soc_ctxt) {
}

// source line 4024
unsafe extern "C" fn wlan_soc_local_pkt_capture_cfg_attach(mut psoc: *mut cdp_ctrl_objmgr_psoc, mut wlan_cfg_ctx: *mut wlan_cfg_dp_soc_ctxt) {
}

// source line 4031
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_soc_update_tgt_params(mut wlan_cfg_ctx: *mut wlan_cfg_dp_soc_ctxt, mut psoc: *mut cdp_ctrl_objmgr_psoc) {
    (*(wlan_cfg_ctx)).reo_rings_mapping = (*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_REO_RINGS_MAP_internal;
}

// source line 4068
unsafe extern "C" fn wlan_soc_sawf_stats_cfg_attach(mut psoc: *mut cdp_ctrl_objmgr_psoc, mut wlan_cfg_ctx: *mut wlan_cfg_dp_soc_ctxt) {
}

// source line 4073
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_sawf_stats_config(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> u8 {
    return (0 as u8);
}

// source line 4080
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_set_sawf_stats_config(mut cfg: *mut wlan_cfg_dp_soc_ctxt, mut val: u8) {
}

// source line 4103
unsafe extern "C" fn wlan_soc_tx_packet_inspect_attach(mut psoc: *mut cdp_ctrl_objmgr_psoc, mut wlan_cfg_ctx: *mut wlan_cfg_dp_soc_ctxt) {
}

// source line 4125
unsafe extern "C" fn wlan_soc_ast_cfg_attach(mut psoc: *mut cdp_ctrl_objmgr_psoc, mut wlan_cfg_ctx: *mut wlan_cfg_dp_soc_ctxt) {
}

// source line 4148
unsafe extern "C" fn wlan_soc_umac_reset_cfg_attach(mut psoc: *mut cdp_ctrl_objmgr_psoc, mut wlan_cfg_ctx: *mut wlan_cfg_dp_soc_ctxt) {
}

// source line 4198
unsafe extern "C" fn wlan_soc_sawf_mcast_attach(mut psoc: *mut cdp_ctrl_objmgr_psoc, mut wlan_cfg_ctx: *mut wlan_cfg_dp_soc_ctxt) {
}

// source line 4204
unsafe extern "C" fn wlan_soc_sawf_reclaim_timer_val_attach(mut psoc: *mut cdp_ctrl_objmgr_psoc, mut wlan_cfg_ctx: *mut wlan_cfg_dp_soc_ctxt) {
}

// source line 4211
unsafe extern "C" fn wlan_soc_sawf_msduq_tid_skid_cfg_attach(mut psoc: *mut cdp_ctrl_objmgr_psoc, mut wlan_cfg_ctx: *mut wlan_cfg_dp_soc_ctxt) {
}

// source line 4220
unsafe extern "C" fn wlan_soc_lapb_cfg_attach(mut psoc: *mut cdp_ctrl_objmgr_psoc, mut wlan_cfg_ctx: *mut wlan_cfg_dp_soc_ctxt) {
    (*(wlan_cfg_ctx)).is_lapb_enabled = (*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_WLAN_SUPPORT_LAPB_internal;
}

// source line 4226
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_is_lapb_enabled(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> bool {
    return (*(cfg)).is_lapb_enabled;
}

// source line 4245
#[inline(always)]
unsafe extern "C" fn wlan_soc_rx_buffer_recycle_cfg_attach(mut psoc: *mut cdp_ctrl_objmgr_psoc, mut wlan_cfg_ctx: *mut wlan_cfg_dp_soc_ctxt) {
    (*(wlan_cfg_ctx)).dp_rx_buffer_recycle_enabled = (*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_RX_BUFFER_RECYCLE_ENABLE_internal;
}

// source line 4269
#[inline(always)]
unsafe extern "C" fn wlan_soc_tx_page_pool_cfg_attach(mut psoc: *mut cdp_ctrl_objmgr_psoc, mut wlan_cfg_ctx: *mut wlan_cfg_dp_soc_ctxt) {
}

// source line 4277
#[inline(always)]
unsafe extern "C" fn wlan_soc_direct_link_cfg_attach(mut psoc: *mut cdp_ctrl_objmgr_psoc, mut wlan_cfg_ctx: *mut wlan_cfg_dp_soc_ctxt) {
    let mut qdf_dev: *mut __qdf_device = wlan_psoc_get_qdf_dev(((((psoc) as *mut core::ffi::c_void)) as *mut wlan_objmgr_psoc));
    (*(wlan_cfg_ctx)).is_audio_shared_iommu_group = pld_is_audio_shared_iommu_group((*(qdf_dev)).dev);
}

// source line 4308
#[inline(always)]
unsafe extern "C" fn wlan_soc_dp_proto_stats_cfg_attach(mut psoc: *mut cdp_ctrl_objmgr_psoc, mut wlan_cfg_ctx: *mut wlan_cfg_dp_soc_ctxt) {
}

// source line 4313
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_dp_proto_stats(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> bool {
    return ((0 as i32)) != 0;
}

// source line 4336
#[inline(always)]
unsafe extern "C" fn wlan_soc_dp_eapol_stats_cfg_attach(mut psoc: *mut cdp_ctrl_objmgr_psoc, mut wlan_cfg_ctx: *mut wlan_cfg_dp_soc_ctxt) {
}

// source line 4341
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_dp_eapol_stats(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> bool {
    return ((0 as i32)) != 0;
}

// source line 4575
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_soc_attach(mut psoc: *mut cdp_ctrl_objmgr_psoc) -> *mut wlan_cfg_dp_soc_ctxt {
    let mut wlan_cfg_ctx: *mut wlan_cfg_dp_soc_ctxt = ((__qdf_mem_malloc((824u64), ((b"wlan_cfg_soc_attach\0".as_ptr()) as *const u8), (((4578 as i32)) as u32))) as *mut wlan_cfg_dp_soc_ctxt);
    let mut gro_bit_set: u32 = 0 as u32;
    if (!(!(wlan_cfg_ctx).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_cfg_dp_soc_ctxt);
    }
    wlan_minidump_log(((wlan_cfg_ctx) as *mut core::ffi::c_void), (824u64), ((psoc) as *mut core::ffi::c_void), (((25 as i32)) as u32), ((b"wlan_cfg_dp_soc_ctxt\0".as_ptr()) as *const u8));
    (*(wlan_cfg_ctx)).rxdma1_enable = ((1 as i32)) != 0;
    (*(wlan_cfg_ctx)).num_int_ctxts = (18 as i32);
    (*(wlan_cfg_ctx)).max_clients = (((*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_MAX_CLIENTS_internal) as i32);
    (*(wlan_cfg_ctx)).max_alloc_size = (((*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_MAX_ALLOC_SIZE_internal) as i32);
    (*(wlan_cfg_ctx)).per_pdev_tx_ring = (((*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_PDEV_TX_RING_internal) as i32);
    (*(wlan_cfg_ctx)).num_reo_dest_rings = (((*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_REO_DEST_RINGS_internal) as i32);
    (*(wlan_cfg_ctx)).num_tcl_data_rings = (((*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_TCL_DATA_RINGS_internal) as i32);
    (*(wlan_cfg_ctx)).num_tx_comp_rings = (((*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_TX_COMP_RINGS_internal) as i32);
    (*(wlan_cfg_ctx)).num_nss_reo_dest_rings = (((*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_NSS_REO_DEST_RINGS_internal) as i32);
    (*(wlan_cfg_ctx)).num_nss_tcl_data_rings = (((*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_NSS_TCL_DATA_RINGS_internal) as i32);
    (*(wlan_cfg_ctx)).per_pdev_rx_ring = (((*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_PDEV_RX_RING_internal) as i32);
    (*(wlan_cfg_ctx)).per_pdev_lmac_ring = (((*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_PDEV_LMAC_RING_internal) as i32);
    (*(wlan_cfg_ctx)).num_tx_desc_pool = (6 as i32);
    (*(wlan_cfg_ctx)).num_tx_ext_desc_pool = (((*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_TX_EXT_DESC_POOLS_internal) as i32);
    (*(wlan_cfg_ctx)).num_tx_desc = (((*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_TX_DESC_internal) as i32);
    (*(wlan_cfg_ctx)).num_tx_spl_desc = (((*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_TX_SPL_DESC_internal) as i32);
    (*(wlan_cfg_ctx)).min_tx_desc = (16 as i32);
    (*(wlan_cfg_ctx)).num_tx_ext_desc = (((*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_TX_EXT_DESC_internal) as i32);
    (*(wlan_cfg_ctx)).htt_packet_type = (((*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_HTT_PACKET_TYPE_internal) as i32);
    (*(wlan_cfg_ctx)).max_peer_id = (((*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_MAX_PEER_ID_internal) as i32);
    (*(wlan_cfg_ctx)).time_control_bp = (((*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_TIME_CONTROL_BP_internal) as i32);
    (*(wlan_cfg_ctx)).qref_control_size = (((*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_QREF_CONTROL_SIZE_internal) as i32);
    (*(wlan_cfg_ctx)).tx_comp_ring_size = (((*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_TX_COMPL_RING_SIZE_internal) as i32);
    (*(wlan_cfg_ctx)).tx_ring_size = (((*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_TX_RING_SIZE_internal) as i32);
    (*(wlan_cfg_ctx)).reo_dst_ring_size = (((*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_RX_DESTINATION_RING_internal) as i32);
    (*(wlan_cfg_ctx)).tx_comp_ring_size_nss = (((*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_NSS_COMP_RING_SIZE_internal) as i32);
    (*(wlan_cfg_ctx)).int_batch_threshold_tx = (((*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_INT_BATCH_THRESHOLD_TX_internal) as i32);
    (*(wlan_cfg_ctx)).int_timer_threshold_tx = (((*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_INT_TIMER_THRESHOLD_TX_internal) as i32);
    (*(wlan_cfg_ctx)).int_batch_threshold_rx = (((*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_INT_BATCH_THRESHOLD_RX_internal) as i32);
    (*(wlan_cfg_ctx)).int_timer_threshold_rx = (((*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_INT_TIMER_THRESHOLD_RX_internal) as i32);
    (*(wlan_cfg_ctx)).int_batch_threshold_other = (((*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_INT_BATCH_THRESHOLD_OTHER_internal) as i32);
    (*(wlan_cfg_ctx)).int_timer_threshold_other = (((*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_INT_TIMER_THRESHOLD_OTHER_internal) as i32);
    (*(wlan_cfg_ctx)).int_batch_threshold_mon_dest = (((*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_INT_BATCH_THRESHOLD_MON_DEST_internal) as i32);
    (*(wlan_cfg_ctx)).int_timer_threshold_mon_dest = (((*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_INT_TIMER_THRESHOLD_MON_DEST_internal) as i32);
    (*(wlan_cfg_ctx)).int_batch_threshold_ppe2tcl = (((*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_INT_BATCH_THRESHOLD_PPE2TCL_internal) as i32);
    (*(wlan_cfg_ctx)).int_timer_threshold_ppe2tcl = (((*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_INT_TIMER_THRESHOLD_PPE2TCL_internal) as i32);
    (*(wlan_cfg_ctx)).pktlog_buffer_size = (((*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_PKTLOG_BUFFER_SIZE_internal) as u8);
    wlan_cfg_set_hw_mac_idx(wlan_cfg_ctx, (0 as i32), (0 as i32));
    (*(wlan_cfg_ctx)).base_hw_macid = (((*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_BASE_HW_MAC_ID_internal) as i32);
    (*(wlan_cfg_ctx)).rx_hash = (*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_RX_HASH_internal;
    (*(wlan_cfg_ctx)).tso_enabled = (*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_TSO_internal;
    (*(wlan_cfg_ctx)).lro_enabled = (*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_LRO_internal;
    (*(wlan_cfg_ctx)).sg_enabled = (*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_SG_internal;
    gro_bit_set = (*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_GRO_internal;
    if (((((gro_bit_set) as u64)) & ((1 as u64)))) != 0 {
        (*(wlan_cfg_ctx)).gro_enabled = ((1 as i32)) != 0;
        if (((((gro_bit_set) as u64)) & ((2 as u64)))) != 0 {
            (*(wlan_cfg_ctx)).tc_based_dynamic_gro = ((1 as i32)) != 0;
        }
    }
    (*(wlan_cfg_ctx)).tc_ingress_prio = (*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_TC_INGRESS_PRIO_internal;
    (*(wlan_cfg_ctx)).ol_tx_csum_enabled = (*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_OL_TX_CSUM_internal;
    (*(wlan_cfg_ctx)).ol_rx_csum_enabled = (*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_OL_RX_CSUM_internal;
    (*(wlan_cfg_ctx)).rawmode_enabled = (*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_RAWMODE_internal;
    (*(wlan_cfg_ctx)).peer_flow_ctrl_enabled = (*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_PEER_FLOW_CTRL_internal;
    (*(wlan_cfg_ctx)).napi_enabled = (*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_NAPI_internal;
    (*(wlan_cfg_ctx)).p2p_tcp_udp_checksumoffload = (*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_P2P_TCP_UDP_CKSUM_OFFLOAD_internal;
    (*(wlan_cfg_ctx)).nan_tcp_udp_checksumoffload = (*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_NAN_TCP_UDP_CKSUM_OFFLOAD_internal;
    (*(wlan_cfg_ctx)).tcp_udp_checksumoffload = (*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_TCP_UDP_CKSUM_OFFLOAD_internal;
    (*(wlan_cfg_ctx)).legacy_mode_checksumoffload_disable = (*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_LEGACY_MODE_CSUM_DISABLE_internal;
    (*(wlan_cfg_ctx)).per_pkt_trace = (*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_PER_PKT_LOGGING_internal;
    (*(wlan_cfg_ctx)).defrag_timeout_check = (*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_DEFRAG_TIMEOUT_CHECK_internal;
    (*(wlan_cfg_ctx)).rx_defrag_min_timeout = (((*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_RX_DEFRAG_TIMEOUT_internal) as i32);
    (*(wlan_cfg_ctx)).wbm_release_ring = (((*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_WBM_RELEASE_RING_internal) as i32);
    (*(wlan_cfg_ctx)).tcl_cmd_credit_ring = (((*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_TCL_CMD_CREDIT_RING_internal) as i32);
    (*(wlan_cfg_ctx)).tcl_status_ring = (((*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_TCL_STATUS_RING_internal) as i32);
    (*(wlan_cfg_ctx)).reo_reinject_ring = (((*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_REO_REINJECT_RING_internal) as i32);
    (*(wlan_cfg_ctx)).rx_release_ring = (((*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_RX_RELEASE_RING_internal) as i32);
    (*(wlan_cfg_ctx)).reo_exception_ring = (((*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_REO_EXCEPTION_RING_internal) as i32);
    (*(wlan_cfg_ctx)).reo_cmd_ring = (((*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_REO_CMD_RING_internal) as i32);
    (*(wlan_cfg_ctx)).reo_status_ring = (((*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_REO_STATUS_RING_internal) as i32);
    (*(wlan_cfg_ctx)).rxdma_refill_ring = (((*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_RXDMA_REFILL_RING_internal) as i32);
    (*(wlan_cfg_ctx)).rxdma_scan_radio_refill_ring = (((*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_RXDMA_SCAN_RADIO_REFILL_RING_internal) as i32);
    (*(wlan_cfg_ctx)).rxdma_refill_lt_disable = (*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_RXDMA_REFILL_LT_DISABLE_internal;
    (*(wlan_cfg_ctx)).rxdma_scan_radio_refill_lt_disable = (*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_RXDMA_SCAN_RADIO_REFILL_LT_DISABLE_internal;
    (*(wlan_cfg_ctx)).tx_desc_limit_0 = (((*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_TX_DESC_LIMIT_0_internal) as i32);
    (*(wlan_cfg_ctx)).tx_desc_limit_1 = (((*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_TX_DESC_LIMIT_1_internal) as i32);
    (*(wlan_cfg_ctx)).tx_desc_limit_2 = (((*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_TX_DESC_LIMIT_2_internal) as i32);
    (*(wlan_cfg_ctx)).tx_device_limit = (((*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_TX_DEVICE_LIMIT_internal) as i32);
    (*(wlan_cfg_ctx)).tx_spl_device_limit = (((*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_TX_SPL_DEVICE_LIMIT_internal) as i32);
    (*(wlan_cfg_ctx)).tx_sw_internode_queue = (((*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_TX_SW_INTERNODE_QUEUE_internal) as i32);
    (*(wlan_cfg_ctx)).rxdma_err_dst_ring = (((*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_RXDMA_ERR_DST_RING_internal) as i32);
    (*(wlan_cfg_ctx)).enable_data_stall_detection = (*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_ENABLE_DATA_STALL_DETECTION_internal;
    (*(wlan_cfg_ctx)).tx_flow_start_queue_offset = (*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_TX_FLOW_START_QUEUE_OFFSET_internal;
    (*(wlan_cfg_ctx)).tx_flow_stop_queue_threshold = (*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_TX_FLOW_STOP_QUEUE_TH_internal;
    (*(wlan_cfg_ctx)).disable_intra_bss_fwd = (*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_AP_STA_SECURITY_SEPERATION_internal;
    (*(wlan_cfg_ctx)).rx_sw_desc_weight = (((*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_RX_SW_DESC_WEIGHT_internal) as i32);
    (*(wlan_cfg_ctx)).rx_sw_desc_num = (((*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_RX_SW_DESC_NUM_internal) as i32);
    (*(wlan_cfg_ctx)).rx_toeplitz_hash_key = (((((&raw const (rx_fst_toeplitz_key))) as *const u8)) as *mut u8);
    (*(wlan_cfg_ctx)).rx_flow_max_search = (((16 as i32)) as u16);
    (*(wlan_cfg_ctx)).is_rx_flow_tag_enabled = (*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_RX_FLOW_TAG_ENABLE_internal;
    (*(wlan_cfg_ctx)).fse_3_tuple_enable = (*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_FSE3_TUPLE_ENABLE_internal;
    (*(wlan_cfg_ctx)).is_rx_flow_search_table_per_pdev = (*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_RX_FLOW_SEARCH_TABLE_PER_PDEV_internal;
    (*(wlan_cfg_ctx)).rx_flow_search_table_size = (((*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_RX_FLOW_SEARCH_TABLE_SIZE_internal) as u16);
    (*(wlan_cfg_ctx)).is_rx_mon_protocol_flow_tag_enabled = (*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_RX_MON_PROTOCOL_FLOW_TAG_ENABLE_internal;
    (*(wlan_cfg_ctx)).mon_drop_thresh = (((*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_RXDMA_MONITOR_RX_DROP_THRESHOLD_internal) as i32);
    (*(wlan_cfg_ctx)).reo_rings_mapping = (*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_REO_RINGS_MAP_internal;
    (*(wlan_cfg_ctx)).pext_stats_enabled = (*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_PEER_EXT_STATS_internal;
    wlan_soc_dp_stats_max_window_attach(psoc, wlan_cfg_ctx);
    wlan_soc_dp_stats_max_pkt_per_window_attach(psoc, wlan_cfg_ctx);
    (*(wlan_cfg_ctx)).jitter_stats_enabled = (*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_PEER_JITTER_STATS_internal;
    (*(wlan_cfg_ctx)).peer_link_stats_enabled = (*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_PEER_LINK_STATS_internal;
    (*(wlan_cfg_ctx)).is_rx_buff_pool_enabled = (*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_RX_BUFF_POOL_ENABLE_internal;
    (*(wlan_cfg_ctx)).is_rx_refill_buff_pool_enabled = (*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_RX_REFILL_BUFF_POOL_ENABLE_internal;
    (*(wlan_cfg_ctx)).enable_dp_buf_page_frag_alloc = (*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_BUFS_PAGE_FRAG_ALLOCS_internal;
    (*(wlan_cfg_ctx)).rx_refill_buff_pool_size = (2048 as i32);
    (*(wlan_cfg_ctx)).rx_pending_high_threshold = (*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_RX_PENDING_HL_THRESHOLD_internal;
    (*(wlan_cfg_ctx)).rx_pending_low_threshold = (*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_RX_PENDING_LO_THRESHOLD_internal;
    (*(wlan_cfg_ctx)).is_poll_mode_enabled = (*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_POLL_MODE_ENABLE_internal;
    (*(wlan_cfg_ctx)).is_swlm_enabled = (((*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_SWLM_ENABLE_internal) as u8);
    (*(wlan_cfg_ctx)).fst_in_cmem = (*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_RX_FST_IN_CMEM_internal;
    (*(wlan_cfg_ctx)).tx_per_pkt_vdev_id_check = (*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_TX_PER_PKT_VDEV_ID_CHECK_internal;
    (*(wlan_cfg_ctx)).radio0_rx_default_reo = (((*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_RX_RADIO_0_DEFAULT_REO_internal) as u8);
    (*(wlan_cfg_ctx)).radio1_rx_default_reo = (((*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_RX_RADIO_1_DEFAULT_REO_internal) as u8);
    (*(wlan_cfg_ctx)).radio2_rx_default_reo = (((*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_RX_RADIO_2_DEFAULT_REO_internal) as u8);
    (*(wlan_cfg_ctx)).wow_check_rx_pending_enable = (*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_WOW_CHECK_RX_PENDING_internal;
    (*(wlan_cfg_ctx)).delay_mon_replenish = (*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_DELAY_MON_REPLENISH_internal;
    (*(wlan_cfg_ctx)).num_global_tx_desc = (((*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_TX_DESC_GLOBAL_COUNT_internal) as i32);
    (*(wlan_cfg_ctx)).num_global_spcl_tx_desc = (((*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_SPCL_TX_DESC_GLOBAL_COUNT_internal) as i32);
    (*(wlan_cfg_ctx)).rx_mon_buf_ring_size = (*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_RXDMA_MONITOR_BUF_RING_internal;
    (*(wlan_cfg_ctx)).tx_mon_buf_ring_size = (*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_TX_MONITOR_BUF_RING_internal;
    (*(wlan_cfg_ctx)).tx_mon_ring_fill_level = (*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_TX_MONITOR_RING_FILL_LEVEL_internal;
    (*(wlan_cfg_ctx)).rx_mon_wq_threshold = (((*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_RX_MON_WQ_THRESHOLD_internal) as u8);
    (*(wlan_cfg_ctx)).rx_mon_wq_depth = (((*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_RX_MON_WQ_DEPTH_internal) as u8);
    wlan_soc_ipa_cfg_attach(psoc, wlan_cfg_ctx);
    wlan_soc_hw_cc_cfg_attach(psoc, wlan_cfg_ctx);
    wlan_soc_ppe_cfg_attach(psoc, wlan_cfg_ctx);
    wlan_soc_mlo_cfg_attach(psoc, wlan_cfg_ctx);
    wlan_soc_vdev_hw_stats_cfg_attach(psoc, wlan_cfg_ctx);
    (*(wlan_cfg_ctx)).num_rxdma_dst_rings_per_pdev = (((2 as i32)) as u8);
    (*(wlan_cfg_ctx)).num_rxdma_status_rings_per_pdev = (((1 as i32)) as u8);
    wlan_soc_tx_capt_cfg_attach(psoc, wlan_cfg_ctx);
    (*(wlan_cfg_ctx)).mpdu_retry_threshold_1 = (((*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_MPDU_RETRY_THRESHOLD_1_internal) as u8);
    (*(wlan_cfg_ctx)).mpdu_retry_threshold_2 = (((*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_MPDU_RETRY_THRESHOLD_2_internal) as u8);
    (*(wlan_cfg_ctx)).napi_scale_factor = (((*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_NAPI_SCALE_FACTOR_internal) as u8);
    wlan_soc_sawf_stats_cfg_attach(psoc, wlan_cfg_ctx);
    (*(wlan_cfg_ctx)).is_handle_invalid_decap_type_disabled = (*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_HANDLE_INVALID_DECAP_TYPE_DISABLE_internal;
    (*(wlan_cfg_ctx)).txmon_sw_peer_filtering = (*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_TXMON_SW_PEER_FILTERING_internal;
    (*(wlan_cfg_ctx)).txmon_disable_hw_filter = (*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_TXMON_DISABLE_HW_FILTER_internal;
    (*(wlan_cfg_ctx)).pointer_timer_threshold_rx = (((*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_POINTER_TIMER_THRESHOLD_RX_internal) as u16);
    (*(wlan_cfg_ctx)).pointer_num_threshold_rx = (((*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_POINTER_NUM_THRESHOLD_RX_internal) as u8);
    wlan_soc_tx_packet_inspect_attach(psoc, wlan_cfg_ctx);
    wlan_soc_local_pkt_capture_cfg_attach(psoc, wlan_cfg_ctx);
    wlan_soc_lapb_cfg_attach(psoc, wlan_cfg_ctx);
    (*(wlan_cfg_ctx)).special_frame_msk = (*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_SPECIAL_FRAME_MSK_internal;
    wlan_soc_umac_reset_cfg_attach(psoc, wlan_cfg_ctx);
    (*(wlan_cfg_ctx)).rx_buffer_size = (((*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_RX_BUFFER_SIZE_internal) as i32);
    (*(wlan_cfg_ctx)).avg_rate_stats_filter_val = (((*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_STATS_AVG_RATE_FILTER_internal) as u16);
    wlan_soc_ast_cfg_attach(psoc, wlan_cfg_ctx);
    wlan_soc_sawf_mcast_attach(psoc, wlan_cfg_ctx);
    wlan_soc_sawf_reclaim_timer_val_attach(psoc, wlan_cfg_ctx);
    wlan_soc_sawf_msduq_tid_skid_cfg_attach(psoc, wlan_cfg_ctx);
    wlan_soc_direct_link_cfg_attach(psoc, wlan_cfg_ctx);
    wlan_soc_rx_buffer_recycle_cfg_attach(psoc, wlan_cfg_ctx);
    (*(wlan_cfg_ctx)).rxmon_mgmt_linearization = (*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_RXMON_MGMT_LINEARIZATION_internal;
    wlan_soc_dp_proto_stats_cfg_attach(psoc, wlan_cfg_ctx);
    wlan_soc_dp_eapol_stats_cfg_attach(psoc, wlan_cfg_ctx);
    wlan_soc_tx_page_pool_cfg_attach(psoc, wlan_cfg_ctx);
    return wlan_cfg_ctx;
}

// source line 4893
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_soc_detach(mut wlan_cfg_ctx: *mut wlan_cfg_dp_soc_ctxt) {
    __qdf_mem_free(((wlan_cfg_ctx) as *mut core::ffi::c_void));
}

// source line 4899
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_pdev_attach(mut psoc: *mut cdp_ctrl_objmgr_psoc) -> *mut wlan_cfg_dp_pdev_ctxt {
    let mut wlan_cfg_ctx: *mut wlan_cfg_dp_pdev_ctxt = ((__qdf_mem_malloc((40u64), ((b"wlan_cfg_pdev_attach\0".as_ptr()) as *const u8), (((4902 as i32)) as u32))) as *mut wlan_cfg_dp_pdev_ctxt);
    if (!(!(wlan_cfg_ctx).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_cfg_dp_pdev_ctxt);
    }
    wlan_minidump_log(((wlan_cfg_ctx) as *mut core::ffi::c_void), (40u64), ((psoc) as *mut core::ffi::c_void), (((24 as i32)) as u32), ((b"wlan_cfg_dp_pdev_ctxt\0".as_ptr()) as *const u8));
    (*(wlan_cfg_ctx)).rx_dma_buf_ring_size = (((*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_RXDMA_BUF_RING_internal) as i32);
    (*(wlan_cfg_ctx)).dma_mon_buf_ring_size = (((*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_RXDMA_MONITOR_BUF_RING_internal) as i32);
    (*(wlan_cfg_ctx)).dma_rx_mon_dest_ring_size = (((*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_RXDMA_MONITOR_DST_RING_internal) as i32);
    (*(wlan_cfg_ctx)).dma_tx_mon_dest_ring_size = (((*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_TX_MONITOR_DST_RING_internal) as i32);
    (*(wlan_cfg_ctx)).dma_mon_status_ring_size = (((*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_RXDMA_MONITOR_STATUS_RING_internal) as i32);
    (*(wlan_cfg_ctx)).rxdma_monitor_desc_ring = (((*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_RXDMA_MONITOR_DESC_RING_internal) as i32);
    (*(wlan_cfg_ctx)).num_mac_rings = (2 as i32);
    (*(wlan_cfg_ctx)).sw2rxdma_link_ring_size = (((*(cfg_psoc_get_values(((psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_SW2RXDMA_LINK_RING_internal) as i32);
    return wlan_cfg_ctx;
}

// source line 4928
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_set_mon_delayed_replenish_entries(mut cfg: *mut wlan_cfg_dp_soc_ctxt, mut val: u32) {
    (*(cfg)).delayed_replenish_entries = val;
}

// source line 4937
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_mon_delayed_replenish_entries(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> i32 {
    return (((*(cfg)).delayed_replenish_entries) as i32);
}

// source line 4942
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_pdev_detach(mut wlan_cfg_ctx: *mut wlan_cfg_dp_pdev_ctxt) {
    if !(wlan_cfg_ctx).is_null() {
        __qdf_mem_free(((wlan_cfg_ctx) as *mut core::ffi::c_void));
    }
}

// source line 4948
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_mon_drop_thresh(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> i32 {
    return (*(cfg)).mon_drop_thresh;
}

// source line 4953
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_set_num_contexts(mut cfg: *mut wlan_cfg_dp_soc_ctxt, mut num: i32) {
    (*(cfg)).num_int_ctxts = num;
}

// source line 4958
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_set_max_peer_id(mut cfg: *mut wlan_cfg_dp_soc_ctxt, mut val: u32) {
    (*(cfg)).max_peer_id = ((val) as i32);
}

// source line 4963
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_set_max_ast_idx(mut cfg: *mut wlan_cfg_dp_soc_ctxt, mut val: u32) {
    (*(cfg)).max_ast_idx = ((val) as i32);
    if (((*(cfg)).resv_ast_idx) > ((*(cfg)).max_ast_idx)) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: resv_ast_idx %u is greater than max_ast_idx %u\0".as_ptr()) as *const u8), ((b"wlan_cfg_set_max_ast_idx\0".as_ptr()) as *const u8), (*(cfg)).resv_ast_idx, (*(cfg)).max_ast_idx);
        (*(cfg)).resv_ast_idx = (*(cfg)).max_ast_idx;
    }
}

// source line 4974
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_max_ast_idx(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> i32 {
    return (*(cfg)).max_ast_idx;
}

// source line 4981
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_set_tx_ring_mask(mut cfg: *mut wlan_cfg_dp_soc_ctxt, mut context: i32, mut mask: i32) {
    (*((((&raw mut (*(cfg)).int_tx_ring_mask)) as *mut u8)).wrapping_offset((context) as isize)) = ((mask) as u8);
}

// source line 4987
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_set_rx_ring_mask(mut cfg: *mut wlan_cfg_dp_soc_ctxt, mut context: i32, mut mask: i32) {
    (*((((&raw mut (*(cfg)).int_rx_ring_mask)) as *mut u8)).wrapping_offset((context) as isize)) = ((mask) as u8);
}

// source line 4993
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_set_rx_mon_ring_mask(mut cfg: *mut wlan_cfg_dp_soc_ctxt, mut context: i32, mut mask: i32) {
    (*((((&raw mut (*(cfg)).int_rx_mon_ring_mask)) as *mut u8)).wrapping_offset((context) as isize)) = ((mask) as u8);
}

// source line 4999
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_set_tx_mon_ring_mask(mut cfg: *mut wlan_cfg_dp_soc_ctxt, mut context: i32, mut mask: i32) {
    (*((((&raw mut (*(cfg)).int_tx_mon_ring_mask)) as *mut u8)).wrapping_offset((context) as isize)) = ((mask) as u8);
}

// source line 5005
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_host2rxdma_mon_ring_mask(mut cfg: *mut wlan_cfg_dp_soc_ctxt, mut context: i32) -> i32 {
    return (((*((((&raw mut (*(cfg)).int_host2rxdma_mon_ring_mask)) as *mut u8)).wrapping_offset((context) as isize))) as i32);
}

// source line 5011
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_set_host2rxdma_mon_ring_mask(mut cfg: *mut wlan_cfg_dp_soc_ctxt, mut context: i32, mut mask: i32) {
    (*((((&raw mut (*(cfg)).int_host2rxdma_mon_ring_mask)) as *mut u8)).wrapping_offset((context) as isize)) = ((mask) as u8);
}

// source line 5017
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_rxdma2host_mon_ring_mask(mut cfg: *mut wlan_cfg_dp_soc_ctxt, mut context: i32) -> i32 {
    return (((*((((&raw mut (*(cfg)).int_rxdma2host_mon_ring_mask)) as *mut u8)).wrapping_offset((context) as isize))) as i32);
}

// source line 5023
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_set_rxdma2host_mon_ring_mask(mut cfg: *mut wlan_cfg_dp_soc_ctxt, mut context: i32, mut mask: i32) {
    (*((((&raw mut (*(cfg)).int_rxdma2host_mon_ring_mask)) as *mut u8)).wrapping_offset((context) as isize)) = ((mask) as u8);
}

// source line 5029
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_set_rxdma2host_ring_mask(mut cfg: *mut wlan_cfg_dp_soc_ctxt, mut context: i32, mut mask: i32) {
    (*((((&raw mut (*(cfg)).int_rxdma2host_ring_mask)) as *mut u8)).wrapping_offset((context) as isize)) = ((mask) as u8);
}

// source line 5035
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_rxdma2host_ring_mask(mut cfg: *mut wlan_cfg_dp_soc_ctxt, mut context: i32) -> i32 {
    return (((*((((&raw mut (*(cfg)).int_rxdma2host_ring_mask)) as *mut u8)).wrapping_offset((context) as isize))) as i32);
}

// source line 5041
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_set_host2rxdma_ring_mask(mut cfg: *mut wlan_cfg_dp_soc_ctxt, mut context: i32, mut mask: i32) {
    (*((((&raw mut (*(cfg)).int_host2rxdma_ring_mask)) as *mut u8)).wrapping_offset((context) as isize)) = ((mask) as u8);
}

// source line 5047
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_host2rxdma_ring_mask(mut cfg: *mut wlan_cfg_dp_soc_ctxt, mut context: i32) -> i32 {
    return (((*((((&raw mut (*(cfg)).int_host2rxdma_ring_mask)) as *mut u8)).wrapping_offset((context) as isize))) as i32);
}

// source line 5053
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_rx_near_full_grp_1_mask(mut cfg: *mut wlan_cfg_dp_soc_ctxt, mut context: i32) -> i32 {
    return (((*((((&raw mut (*(cfg)).int_rx_ring_near_full_irq_1_mask)) as *mut u8)).wrapping_offset((context) as isize))) as i32);
}

// source line 5059
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_rx_near_full_grp_2_mask(mut cfg: *mut wlan_cfg_dp_soc_ctxt, mut context: i32) -> i32 {
    return (((*((((&raw mut (*(cfg)).int_rx_ring_near_full_irq_2_mask)) as *mut u8)).wrapping_offset((context) as isize))) as i32);
}

// source line 5065
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_tx_ring_near_full_mask(mut cfg: *mut wlan_cfg_dp_soc_ctxt, mut context: i32) -> i32 {
    return (((*((((&raw mut (*(cfg)).int_tx_ring_near_full_irq_mask)) as *mut u8)).wrapping_offset((context) as isize))) as i32);
}

// source line 5071
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_set_hw_mac_idx(mut cfg: *mut wlan_cfg_dp_soc_ctxt, mut pdev_idx: i32, mut hw_macid: i32) {
    {
        if core::hint::unlikely((!(((pdev_idx) < ((1 as i32)))))) {
            { {
}
_printk(((b"\x013Assertion failed! %s:%s %s:%d\n\0".as_ptr()) as *const u8), ((b"pdev_idx < 1\0".as_ptr()) as *mut u8), ((b"wlan_cfg_set_hw_mac_idx\0".as_ptr()) as *const u8), ((b"cmn/wlan_cfg/wlan_cfg.c\0".as_ptr()) as *mut u8), (5074 as i32)) };
            dump_stack();
            {
                {
                }
            }
        }
    }
    (*((((&raw mut (*(cfg)).hw_macid)) as *mut i32)).wrapping_offset((pdev_idx) as isize)) = hw_macid;
}

// source line 5078
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_hw_mac_idx(mut cfg: *mut wlan_cfg_dp_soc_ctxt, mut pdev_idx: i32) -> i32 {
    {
        if core::hint::unlikely((!(((pdev_idx) < ((1 as i32)))))) {
            { {
}
_printk(((b"\x013Assertion failed! %s:%s %s:%d\n\0".as_ptr()) as *const u8), ((b"pdev_idx < 1\0".as_ptr()) as *mut u8), ((b"wlan_cfg_get_hw_mac_idx\0".as_ptr()) as *const u8), ((b"cmn/wlan_cfg/wlan_cfg.c\0".as_ptr()) as *mut u8), (5080 as i32)) };
            dump_stack();
            {
                {
                }
            }
        }
    }
    return (*((((&raw mut (*(cfg)).hw_macid)) as *mut i32)).wrapping_offset((pdev_idx) as isize));
}

// source line 5086
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_target_pdev_id(mut cfg: *mut wlan_cfg_dp_soc_ctxt, mut hw_macid: i32) -> i32 {
    let mut idx: i32 = 0 as i32;
    {
        idx = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
            if !(((idx) < ((1 as i32)))) { break '__kf_loop_1; }
            if (((*((((&raw mut (*(cfg)).hw_macid)) as *mut i32)).wrapping_offset((idx) as isize))) == (hw_macid)) {
                return ((idx).wrapping_add((1 as i32)));
            }
        }
    }
    {
        if core::hint::unlikely((!(((idx) < ((1 as i32)))))) {
            { {
}
_printk(((b"\x013Assertion failed! %s:%s %s:%d\n\0".as_ptr()) as *const u8), ((b"idx < 1\0".as_ptr()) as *mut u8), ((b"wlan_cfg_get_target_pdev_id\0".as_ptr()) as *const u8), ((b"cmn/wlan_cfg/wlan_cfg.c\0".as_ptr()) as *mut u8), (5095 as i32)) };
            dump_stack();
            {
                {
                }
            }
        }
    }
    return (((4294967295 as u32)) as i32);
}

// source line 5099
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_set_pdev_idx(mut cfg: *mut wlan_cfg_dp_soc_ctxt, mut pdev_idx: i32, mut hw_macid: i32) {
    {
        if core::hint::unlikely((!(((((pdev_idx) < ((1 as i32)))) || (((pdev_idx) == ((255 as i32)))))))) {
            { {
}
_printk(((b"\x013Assertion failed! %s:%s %s:%d\n\0".as_ptr()) as *const u8), ((b"(pdev_idx < 1) || (pdev_idx == 0xFF)\0".as_ptr()) as *mut u8), ((b"wlan_cfg_set_pdev_idx\0".as_ptr()) as *const u8), ((b"cmn/wlan_cfg/wlan_cfg.c\0".as_ptr()) as *mut u8), (5103 as i32)) };
            dump_stack();
            {
                {
                }
            }
        }
    }
    {
        if core::hint::unlikely((!(((hw_macid) < ((2 as i32)))))) {
            { {
}
_printk(((b"\x013Assertion failed! %s:%s %s:%d\n\0".as_ptr()) as *const u8), ((b"hw_macid < 2\0".as_ptr()) as *mut u8), ((b"wlan_cfg_set_pdev_idx\0".as_ptr()) as *const u8), ((b"cmn/wlan_cfg/wlan_cfg.c\0".as_ptr()) as *mut u8), (5104 as i32)) };
            dump_stack();
            {
                {
                }
            }
        }
    }
    (*((((&raw mut (*(cfg)).hw_macid_pdev_id_map)) as *mut i32)).wrapping_offset((hw_macid) as isize)) = pdev_idx;
}

// source line 5108
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_pdev_idx(mut cfg: *mut wlan_cfg_dp_soc_ctxt, mut hw_macid: i32) -> i32 {
    {
        if core::hint::unlikely((!(((hw_macid) < ((2 as i32)))))) {
            { {
}
_printk(((b"\x013Assertion failed! %s:%s %s:%d\n\0".as_ptr()) as *const u8), ((b"hw_macid < 2\0".as_ptr()) as *mut u8), ((b"wlan_cfg_get_pdev_idx\0".as_ptr()) as *const u8), ((b"cmn/wlan_cfg/wlan_cfg.c\0".as_ptr()) as *mut u8), (5110 as i32)) };
            dump_stack();
            {
                {
                }
            }
        }
    }
    return (*((((&raw mut (*(cfg)).hw_macid_pdev_id_map)) as *mut i32)).wrapping_offset((hw_macid) as isize));
}

// source line 5116
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_set_ce_ring_mask(mut cfg: *mut wlan_cfg_dp_soc_ctxt, mut context: i32, mut mask: i32) {
    (*((((&raw mut (*(cfg)).int_ce_ring_mask)) as *mut u8)).wrapping_offset((context) as isize)) = ((mask) as u8);
}

// source line 5122
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_set_rxbuf_ring_mask(mut cfg: *mut wlan_cfg_dp_soc_ctxt, mut context: i32, mut mask: i32) {
    (*((((&raw mut (*(cfg)).int_rx_ring_mask)) as *mut u8)).wrapping_offset((context) as isize)) = ((mask) as u8);
}

// source line 5128
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_set_rx_err_ring_mask(mut cfg: *mut wlan_cfg_dp_soc_ctxt, mut context: i32, mut mask: i32) -> i32 {
    return (({ let __lp = ((((((&raw mut (*(cfg)).int_rx_err_ring_mask)) as *mut u8)).wrapping_offset((context) as isize))) as *mut u8; let __v: u8 = ((mask) as u8); *__lp = __v; __v }) as i32);
}

// source line 5134
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_set_rx_wbm_rel_ring_mask(mut cfg: *mut wlan_cfg_dp_soc_ctxt, mut context: i32, mut mask: i32) -> i32 {
    return (({ let __lp = ((((((&raw mut (*(cfg)).int_rx_wbm_rel_ring_mask)) as *mut u8)).wrapping_offset((context) as isize))) as *mut u8; let __v: u8 = ((mask) as u8); *__lp = __v; __v }) as i32);
}

// source line 5140
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_set_reo_status_ring_mask(mut cfg: *mut wlan_cfg_dp_soc_ctxt, mut context: i32, mut mask: i32) -> i32 {
    return (({ let __lp = ((((((&raw mut (*(cfg)).int_reo_status_ring_mask)) as *mut u8)).wrapping_offset((context) as isize))) as *mut u8; let __v: u8 = ((mask) as u8); *__lp = __v; __v }) as i32);
}

// source line 5146
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_num_contexts(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> i32 {
    return (*(cfg)).num_int_ctxts;
}

// source line 5151
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_tx_ring_mask(mut cfg: *mut wlan_cfg_dp_soc_ctxt, mut context: i32) -> i32 {
    return (((*((((&raw mut (*(cfg)).int_tx_ring_mask)) as *mut u8)).wrapping_offset((context) as isize))) as i32);
}

// source line 5156
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_rx_ring_mask(mut cfg: *mut wlan_cfg_dp_soc_ctxt, mut context: i32) -> i32 {
    return (((*((((&raw mut (*(cfg)).int_rx_ring_mask)) as *mut u8)).wrapping_offset((context) as isize))) as i32);
}

// source line 5161
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_rx_err_ring_mask(mut cfg: *mut wlan_cfg_dp_soc_ctxt, mut context: i32) -> i32 {
    return (((*((((&raw mut (*(cfg)).int_rx_err_ring_mask)) as *mut u8)).wrapping_offset((context) as isize))) as i32);
}

// source line 5167
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_rx_wbm_rel_ring_mask(mut cfg: *mut wlan_cfg_dp_soc_ctxt, mut context: i32) -> i32 {
    return (((*((((&raw mut (*(cfg)).int_rx_wbm_rel_ring_mask)) as *mut u8)).wrapping_offset((context) as isize))) as i32);
}

// source line 5173
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_reo_status_ring_mask(mut cfg: *mut wlan_cfg_dp_soc_ctxt, mut context: i32) -> i32 {
    return (((*((((&raw mut (*(cfg)).int_reo_status_ring_mask)) as *mut u8)).wrapping_offset((context) as isize))) as i32);
}

// source line 5179
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_rx_mon_ring_mask(mut cfg: *mut wlan_cfg_dp_soc_ctxt, mut context: i32) -> i32 {
    return (((*((((&raw mut (*(cfg)).int_rx_mon_ring_mask)) as *mut u8)).wrapping_offset((context) as isize))) as i32);
}

// source line 5185
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_tx_mon_ring_mask(mut cfg: *mut wlan_cfg_dp_soc_ctxt, mut context: i32) -> i32 {
    return (((*((((&raw mut (*(cfg)).int_tx_mon_ring_mask)) as *mut u8)).wrapping_offset((context) as isize))) as i32);
}

// source line 5196
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_ce_ring_mask(mut cfg: *mut wlan_cfg_dp_soc_ctxt, mut context: i32) -> i32 {
    return (((*((((&raw mut (*(cfg)).int_ce_ring_mask)) as *mut u8)).wrapping_offset((context) as isize))) as i32);
}

// source line 5201
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_max_clients(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> u32 {
    return (((*(cfg)).max_clients) as u32);
}

// source line 5206
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_max_alloc_size(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> u32 {
    return (((*(cfg)).max_alloc_size) as u32);
}

// source line 5211
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_per_pdev_tx_ring(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> i32 {
    return (*(cfg)).per_pdev_tx_ring;
}

// source line 5216
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_umac_reset_intr_mask(mut cfg: *mut wlan_cfg_dp_soc_ctxt, mut context: i32) -> i32 {
    return (((*((((&raw mut (*(cfg)).int_umac_reset_intr_mask)) as *mut u8)).wrapping_offset((context) as isize))) as i32);
}

// source line 5223
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_rx_pending_hl_threshold(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> u32 {
    return (*(cfg)).rx_pending_high_threshold;
}

// source line 5229
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_rx_pending_lo_threshold(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> u32 {
    return (*(cfg)).rx_pending_low_threshold;
}

// source line 5234
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_per_pdev_lmac_ring(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> i32 {
    return (*(cfg)).per_pdev_lmac_ring;
}

// source line 5271
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_num_tcl_data_rings(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> i32 {
    return (*(cfg)).num_tcl_data_rings;
}

// source line 5276
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_num_nss_tcl_data_rings(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> i32 {
    return (*(cfg)).num_nss_tcl_data_rings;
}

// source line 5283
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_num_tx_comp_rings(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> i32 {
    return (*(cfg)).num_tx_comp_rings;
}

// source line 5306
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_tx_ring_size(mut cfg: *mut wlan_cfg_dp_soc_ctxt, mut ring_num: i32) -> i32 {
    return (*(cfg)).tx_ring_size;
}

// source line 5311
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_set_tx_ring_size(mut cfg: *mut wlan_cfg_dp_soc_ctxt, mut ring_size: i32) {
    (*(cfg)).tx_ring_size = ring_size;
}

// source line 5318
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_time_control_bp(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> i32 {
    return (*(cfg)).time_control_bp;
}

// source line 5323
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_rx_buffer_size(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> i32 {
    if (((*(cfg)).rx_buffer_size) < ((1664 as i32))) {
        {
            { {
}
_printk(((b"\x013Assertion failed! %s:%s %s:%d\n\0".as_ptr()) as *const u8), ((b"0\0".as_ptr()) as *mut u8), ((b"wlan_cfg_rx_buffer_size\0".as_ptr()) as *const u8), ((b"cmn/wlan_cfg/wlan_cfg.c\0".as_ptr()) as *mut u8), (5326 as i32)) };
            dump_stack();
            {
                {
                }
            }
        }
    }
    return (*(cfg)).rx_buffer_size;
}

// source line 5332
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_qref_control_size(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> i32 {
    return (*(cfg)).qref_control_size;
}

// source line 5365
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_tx_comp_ring_size(mut cfg: *mut wlan_cfg_dp_soc_ctxt, mut ring_num: i32) -> i32 {
    return (*(cfg)).tx_comp_ring_size;
}

// source line 5370
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_set_tx_comp_ring_size(mut cfg: *mut wlan_cfg_dp_soc_ctxt, mut ring_size: i32) {
    (*(cfg)).tx_comp_ring_size = ring_size;
}

// source line 5376
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_set_dp_soc_nss_cfg(mut cfg: *mut wlan_cfg_dp_soc_ctxt, mut nss_cfg: i32) {
    (*(cfg)).nss_cfg = nss_cfg;
    if ((*(cfg)).nss_cfg) != 0 {
        (*(cfg)).tx_comp_ring_size = (*(cfg)).tx_comp_ring_size_nss;
    }
}

// source line 5384
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_per_pdev_rx_ring(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> i32 {
    return (*(cfg)).per_pdev_rx_ring;
}

// source line 5389
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_num_reo_dest_rings(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> i32 {
    return (*(cfg)).num_reo_dest_rings;
}

// source line 5394
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_num_nss_reo_dest_rings(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> i32 {
    return (*(cfg)).num_nss_reo_dest_rings;
}

// source line 5399
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_pkt_type(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> i32 {
    return (*(cfg)).htt_packet_type;
}

// source line 5404
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_num_tx_desc_pool(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> i32 {
    return (*(cfg)).num_tx_desc_pool;
}

// source line 5409
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_set_num_tx_desc_pool(mut cfg: *mut wlan_cfg_dp_soc_ctxt, mut num_pool: i32) {
    (*(cfg)).num_tx_desc_pool = num_pool;
}

// source line 5414
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_num_tx_ext_desc_pool(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> i32 {
    return (*(cfg)).num_tx_ext_desc_pool;
}

// source line 5419
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_set_num_tx_ext_desc_pool(mut cfg: *mut wlan_cfg_dp_soc_ctxt, mut num_pool: i32) {
    (*(cfg)).num_tx_ext_desc_pool = num_pool;
}

// source line 5443
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_reo_dst_ring_size(mut cfg: *mut wlan_cfg_dp_soc_ctxt, mut ring_num: i32) -> i32 {
    return (*(cfg)).reo_dst_ring_size;
}

// source line 5449
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_set_reo_dst_ring_size(mut cfg: *mut wlan_cfg_dp_soc_ctxt, mut reo_dst_ring_size: i32) {
    (*(cfg)).reo_dst_ring_size = reo_dst_ring_size;
}

// source line 5456
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_set_raw_mode_war(mut cfg: *mut wlan_cfg_dp_soc_ctxt, mut raw_mode_war: bool) {
    (*(cfg)).raw_mode_war = raw_mode_war;
}

// source line 5462
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_raw_mode_war(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> bool {
    return (*(cfg)).raw_mode_war;
}

// source line 5467
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_num_global_tx_desc(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> i32 {
    return (*(cfg)).num_global_tx_desc;
}

// source line 5472
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_num_global_spcl_tx_desc(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> i32 {
    return (*(cfg)).num_global_spcl_tx_desc;
}

// source line 5487
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_num_tx_desc(mut cfg: *mut wlan_cfg_dp_soc_ctxt, mut pool_num: i32) -> i32 {
    return (*(cfg)).num_tx_desc;
}

// source line 5494
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_set_num_tx_spl_desc(mut cfg: *mut wlan_cfg_dp_soc_ctxt, mut num_desc: i32) {
    (*(cfg)).num_tx_spl_desc = num_desc;
}

// source line 5499
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_num_tx_spl_desc(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> i32 {
    return (*(cfg)).num_tx_spl_desc;
}

// source line 5527
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_set_num_tx_desc(mut cfg: *mut wlan_cfg_dp_soc_ctxt, mut num_desc: i32) {
    (*(cfg)).num_tx_desc = num_desc;
}

// source line 5532
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_max_tx_desc_pool(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> i32 {
    return wlan_cfg_get_num_tx_desc(cfg, (65535 as i32));
}

// source line 5538
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_min_tx_desc(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> i32 {
    return (*(cfg)).min_tx_desc;
}

// source line 5543
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_num_tx_ext_desc(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> i32 {
    return (*(cfg)).num_tx_ext_desc;
}

// source line 5548
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_set_num_tx_ext_desc(mut cfg: *mut wlan_cfg_dp_soc_ctxt, mut num_ext_desc: i32) {
    (*(cfg)).num_tx_ext_desc = num_ext_desc;
}

// source line 5553
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_max_peer_id(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> u32 {
    return (((*(cfg)).max_peer_id) as u32);
}

// source line 5559
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_dma_mon_buf_ring_size(mut cfg: *mut wlan_cfg_dp_pdev_ctxt) -> i32 {
    return (*(cfg)).dma_mon_buf_ring_size;
}

// source line 5566
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_dma_rx_mon_dest_ring_size(mut cfg: *mut wlan_cfg_dp_pdev_ctxt) -> i32 {
    return (*(cfg)).dma_rx_mon_dest_ring_size;
}

// source line 5573
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_dma_tx_mon_dest_ring_size(mut cfg: *mut wlan_cfg_dp_pdev_ctxt) -> i32 {
    return (*(cfg)).dma_tx_mon_dest_ring_size;
}

// source line 5580
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_dma_mon_stat_ring_size(mut cfg: *mut wlan_cfg_dp_pdev_ctxt) -> i32 {
    return (*(cfg)).dma_mon_status_ring_size;
}

// source line 5588
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_dma_sw2rxdma_link_ring_size(mut cfg: *mut wlan_cfg_dp_pdev_ctxt) -> i32 {
    return (*(cfg)).sw2rxdma_link_ring_size;
}

// source line 5596
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_dma_mon_desc_ring_size(mut cfg: *mut wlan_cfg_dp_pdev_ctxt) -> i32 {
    return (*(cfg)).rxdma_monitor_desc_ring;
}

// source line 5603
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_rx_dma_buf_ring_size(mut cfg: *mut wlan_cfg_dp_pdev_ctxt) -> i32 {
    return (*(cfg)).rx_dma_buf_ring_size;
}

// source line 5608
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_set_rx_dma_buf_ring_size(mut cfg: *mut wlan_cfg_dp_pdev_ctxt, mut ring_size: i32) {
    (*(cfg)).rx_dma_buf_ring_size = ring_size;
}

// source line 5614
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_num_mac_rings(mut cfg: *mut wlan_cfg_dp_pdev_ctxt) -> i32 {
    return (*(cfg)).num_mac_rings;
}

// source line 5621
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_is_gro_enabled(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> bool {
    return (*(cfg)).gro_enabled;
}

// source line 5626
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_is_lro_enabled(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> bool {
    return (*(cfg)).lro_enabled;
}

// source line 5631
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_is_ipa_enabled(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> bool {
    return (*(cfg)).ipa_enabled;
}

// source line 5636
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_set_rx_hash(mut cfg: *mut wlan_cfg_dp_soc_ctxt, mut val: bool) {
    (*(cfg)).rx_hash = val;
}

// source line 5641
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_is_rx_hash_enabled(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> bool {
    return (*(cfg)).rx_hash;
}

// source line 5657
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_set_rx_rr(mut cfg: *mut wlan_cfg_dp_soc_ctxt, mut val: bool) {
}

// source line 5661
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_is_rx_rr_enabled(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> bool {
    return ((0 as i32)) != 0;
}

// source line 5667
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_dp_pdev_nss_enabled(mut cfg: *mut wlan_cfg_dp_pdev_ctxt) -> i32 {
    return (*(cfg)).nss_enabled;
}

// source line 5672
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_set_dp_pdev_nss_enabled(mut cfg: *mut wlan_cfg_dp_pdev_ctxt, mut nss_enabled: i32) {
    (*(cfg)).nss_enabled = nss_enabled;
}

// source line 5677
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_dp_soc_nss_cfg(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> i32 {
    return (*(cfg)).nss_cfg;
}

// source line 5682
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_int_batch_threshold_ppe2tcl(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> i32 {
    return (*(cfg)).int_batch_threshold_ppe2tcl;
}

// source line 5687
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_int_timer_threshold_ppe2tcl(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> i32 {
    return (*(cfg)).int_timer_threshold_ppe2tcl;
}

// source line 5692
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_int_batch_threshold_tx(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> i32 {
    return (*(cfg)).int_batch_threshold_tx;
}

// source line 5697
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_int_timer_threshold_tx(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> i32 {
    return (*(cfg)).int_timer_threshold_tx;
}

// source line 5702
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_int_batch_threshold_rx(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> i32 {
    return (*(cfg)).int_batch_threshold_rx;
}

// source line 5707
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_int_timer_threshold_rx(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> i32 {
    return (*(cfg)).int_timer_threshold_rx;
}

// source line 5712
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_int_batch_threshold_other(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> i32 {
    return (*(cfg)).int_batch_threshold_other;
}

// source line 5717
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_int_timer_threshold_other(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> i32 {
    return (*(cfg)).int_timer_threshold_other;
}

// source line 5722
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_int_batch_threshold_mon_dest(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> i32 {
    return (*(cfg)).int_batch_threshold_mon_dest;
}

// source line 5727
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_int_timer_threshold_mon_dest(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> i32 {
    return (*(cfg)).int_timer_threshold_mon_dest;
}

// source line 5732
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_p2p_checksum_offload(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> i32 {
    return (((*(cfg)).p2p_tcp_udp_checksumoffload) as i32);
}

// source line 5737
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_nan_checksum_offload(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> i32 {
    return (((*(cfg)).nan_tcp_udp_checksumoffload) as i32);
}

// source line 5742
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_checksum_offload(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> i32 {
    return (((*(cfg)).tcp_udp_checksumoffload) as i32);
}

// source line 5747
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_rx_defrag_min_timeout(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> i32 {
    return (*(cfg)).rx_defrag_min_timeout;
}

// source line 5752
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_defrag_timeout_check(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> i32 {
    return (((*(cfg)).defrag_timeout_check) as i32);
}

// source line 5758
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_dp_soc_wbm_release_ring_size(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> i32 {
    return (*(cfg)).wbm_release_ring;
}

// source line 5764
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_dp_soc_tcl_cmd_credit_ring_size(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> i32 {
    return (*(cfg)).tcl_cmd_credit_ring;
}

// source line 5770
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_dp_soc_tcl_status_ring_size(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> i32 {
    return (*(cfg)).tcl_status_ring;
}

// source line 5776
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_dp_soc_reo_reinject_ring_size(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> i32 {
    return (*(cfg)).reo_reinject_ring;
}

// source line 5782
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_dp_soc_rx_release_ring_size(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> i32 {
    return (*(cfg)).rx_release_ring;
}

// source line 5788
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_dp_soc_reo_exception_ring_size(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> i32 {
    return (*(cfg)).reo_exception_ring;
}

// source line 5794
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_dp_soc_reo_cmd_ring_size(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> i32 {
    return (*(cfg)).reo_cmd_ring;
}

// source line 5800
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_dp_soc_reo_status_ring_size(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> i32 {
    return (*(cfg)).reo_status_ring;
}

// source line 5806
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_dp_soc_rxdma_refill_ring_size(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> i32 {
    return (*(cfg)).rxdma_refill_ring;
}

// source line 5812
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_set_dp_soc_rxdma_refill_ring_size(mut cfg: *mut wlan_cfg_dp_soc_ctxt, mut ring_size: i32) {
    (*(cfg)).rxdma_refill_ring = ring_size;
}

// source line 5819
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_dp_soc_rxdma_scan_radio_refill_ring_size(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> i32 {
    return (*(cfg)).rxdma_scan_radio_refill_ring;
}

// source line 5825
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_set_dp_soc_rxdma_scan_radio_refill_ring_size(mut cfg: *mut wlan_cfg_dp_soc_ctxt, mut ring_size: i32) {
    (*(cfg)).rxdma_scan_radio_refill_ring = ring_size;
}

// source line 5831
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_dp_soc_rxdma_refill_lt_disable(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> bool {
    return (*(cfg)).rxdma_refill_lt_disable;
}

// source line 5837
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_set_dp_soc_rxdma_refill_lt_disable(mut cfg: *mut wlan_cfg_dp_soc_ctxt, mut rx_refill_lt_disable: bool) {
    (*(cfg)).rxdma_refill_lt_disable = rx_refill_lt_disable;
}

// source line 5844
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_dp_soc_rxdma_scan_radio_refill_lt_disable(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> bool {
    return (*(cfg)).rxdma_scan_radio_refill_lt_disable;
}

// source line 5850
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_set_dp_soc_rxdma_scan_radio_refill_lt_disable(mut cfg: *mut wlan_cfg_dp_soc_ctxt, mut rx_refill_lt_disable: bool) {
    (*(cfg)).rxdma_scan_radio_refill_lt_disable = rx_refill_lt_disable;
}

// source line 5857
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_dp_soc_tx_desc_limit_0(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> i32 {
    return (*(cfg)).tx_desc_limit_0;
}

// source line 5863
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_dp_soc_tx_desc_limit_1(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> i32 {
    return (*(cfg)).tx_desc_limit_1;
}

// source line 5869
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_dp_soc_tx_desc_limit_2(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> i32 {
    return (*(cfg)).tx_desc_limit_2;
}

// source line 5875
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_dp_soc_tx_device_limit(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> i32 {
    return (*(cfg)).tx_device_limit;
}

// source line 5881
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_dp_soc_tx_spl_device_limit(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> i32 {
    return (*(cfg)).tx_spl_device_limit;
}

// source line 5887
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_dp_soc_tx_sw_internode_queue(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> i32 {
    return (*(cfg)).tx_sw_internode_queue;
}

// source line 5893
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_dp_soc_rxdma_err_dst_ring_size(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> i32 {
    return (*(cfg)).rxdma_err_dst_ring;
}

// source line 5899
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_dp_soc_rx_sw_desc_weight(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> i32 {
    return (*(cfg)).rx_sw_desc_weight;
}

// source line 5907
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_dp_soc_rx_sw_desc_num(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> i32 {
    return (*(cfg)).rx_sw_desc_num;
}

// source line 5913
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_set_dp_soc_rx_sw_desc_num(mut cfg: *mut wlan_cfg_dp_soc_ctxt, mut desc_num: i32) {
    (*(cfg)).rx_sw_desc_num = desc_num;
}

// source line 5920
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_reo_rings_mapping(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> u32 {
    return (*(cfg)).reo_rings_mapping;
}

// source line 5926
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_rx_rings_mapping(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> u32 {
    return (*(cfg)).rx_rings_mapping;
}

// source line 5945
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_dp_stats_max_window_size(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> u32 {
    return (0 as u32);
}

// source line 5951
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_dp_stats_max_pkt_per_window_size(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> u32 {
    return (0 as u32);
}

// source line 5966
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_dp_caps(mut cfg: *mut wlan_cfg_dp_soc_ctxt, mut dp_caps: u32) -> bool {
    match ((dp_caps) as i128) {
        0 => '__kf_sw_1: {
            return (*(cfg)).tso_enabled;
        },
        1 => '__kf_sw_1: {
            return (*(cfg)).lro_enabled;
        },
        2 => '__kf_sw_1: {
            return (*(cfg)).sg_enabled;
        },
        3 => '__kf_sw_1: {
            return (*(cfg)).gro_enabled;
        },
        4 => '__kf_sw_1: {
            return (*(cfg)).ol_tx_csum_enabled;
        },
        5 => '__kf_sw_1: {
            return (*(cfg)).ol_rx_csum_enabled;
        },
        6 => '__kf_sw_1: {
            return (*(cfg)).rawmode_enabled;
        },
        7 => '__kf_sw_1: {
            return (*(cfg)).peer_flow_ctrl_enabled;
        },
        8 => '__kf_sw_1: {
            return ((*(cfg)).notify_frame_support) != 0;
        },
        _ => '__kf_sw_1: {
            return ((0 as i32)) != 0;
        },
    }
    false
}

// source line 5993
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_set_tso_desc_attach_defer(mut cfg: *mut wlan_cfg_dp_soc_ctxt, mut val: bool) {
    (*(cfg)).is_tso_desc_attach_defer = val;
}

// source line 5999
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_is_tso_desc_attach_defer(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> bool {
    return (*(cfg)).is_tso_desc_attach_defer;
}

// source line 6011
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_tx_flow_stop_queue_th(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> i32 {
    return (((*(cfg)).tx_flow_stop_queue_threshold) as i32);
}

// source line 6023
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_tx_flow_start_queue_offset(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> i32 {
    return (((*(cfg)).tx_flow_start_queue_offset) as i32);
}

// source line 6029
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_set_rx_flow_tag_enabled(mut cfg: *mut wlan_cfg_dp_soc_ctxt, mut val: bool) {
    (*(cfg)).is_rx_flow_tag_enabled = val;
}

// source line 6035
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_rx_fst_get_hash_key(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> *mut u8 {
    return (*(cfg)).rx_toeplitz_hash_key;
}

// source line 6040
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_rx_fst_get_max_search(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> u8 {
    return (((*(cfg)).rx_flow_max_search) as u8);
}

// source line 6045
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_is_rx_flow_tag_enabled(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> bool {
    return (*(cfg)).is_rx_flow_tag_enabled;
}

// source line 6052
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_fse_3_tuple_enable(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> bool {
    return (*(cfg)).fse_3_tuple_enable;
}

// source line 6057
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_is_poll_mode_enabled(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> bool {
    return (*(cfg)).is_poll_mode_enabled;
}

// source line 6063
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_set_rx_flow_search_table_per_pdev(mut cfg: *mut wlan_cfg_dp_soc_ctxt, mut val: bool) {
    (*(cfg)).is_rx_flow_search_table_per_pdev = val;
}

// source line 6069
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_is_rx_flow_search_table_per_pdev(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> bool {
    return (*(cfg)).is_rx_flow_search_table_per_pdev;
}

// source line 6074
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_set_rx_flow_search_table_size(mut cfg: *mut wlan_cfg_dp_soc_ctxt, mut val: u16) {
    (*(cfg)).rx_flow_search_table_size = val;
}

// source line 6081
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_rx_flow_search_table_size(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> u16 {
    return (*(cfg)).rx_flow_search_table_size;
}

// source line 6087
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_set_rx_mon_protocol_flow_tag_enabled(mut cfg: *mut wlan_cfg_dp_soc_ctxt, mut val: bool) {
    (*(cfg)).is_rx_mon_protocol_flow_tag_enabled = val;
}

// source line 6094
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_is_rx_mon_protocol_flow_tag_enabled(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> bool {
    return (*(cfg)).is_rx_mon_protocol_flow_tag_enabled;
}

// source line 6102
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_set_tx_per_pkt_vdev_id_check(mut cfg: *mut wlan_cfg_dp_soc_ctxt, mut val: bool) {
    (*(cfg)).tx_per_pkt_vdev_id_check = val;
}

// source line 6109
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_is_tx_per_pkt_vdev_id_check_enabled(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> bool {
    return (*(cfg)).tx_per_pkt_vdev_id_check;
}

// source line 6115
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_set_peer_ext_stats(mut cfg: *mut wlan_cfg_dp_soc_ctxt, mut val: bool) {
    (*(cfg)).pext_stats_enabled = val;
}

// source line 6122
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_set_peer_jitter_stats(mut cfg: *mut wlan_cfg_dp_soc_ctxt, mut val: bool) {
    (*(cfg)).jitter_stats_enabled = val;
}

// source line 6129
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_is_peer_ext_stats_enabled(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> bool {
    return (*(cfg)).pext_stats_enabled;
}

// source line 6134
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_is_fst_in_cmem_enabled(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> bool {
    return (*(cfg)).fst_in_cmem;
}

// source line 6139
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_is_peer_jitter_stats_enabled(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> bool {
    return (*(cfg)).jitter_stats_enabled;
}

// source line 6145
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_set_peer_link_stats(mut cfg: *mut wlan_cfg_dp_soc_ctxt, mut val: bool) {
    (*(cfg)).peer_link_stats_enabled = val;
}

// source line 6153
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_is_peer_link_stats_enabled(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> bool {
    return (*(cfg)).peer_link_stats_enabled;
}

// source line 6160
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_is_dp_buf_page_frag_alloc_enable(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> bool {
    return (*(cfg)).enable_dp_buf_page_frag_alloc;
}

// source line 6166
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_is_rx_buffer_pool_enabled(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> bool {
    return (*(cfg)).is_rx_buff_pool_enabled;
}

// source line 6171
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_is_rx_refill_buffer_pool_enabled(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> bool {
    return (*(cfg)).is_rx_refill_buff_pool_enabled;
}

// source line 6176
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_rx_refill_buf_pool_size(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> i32 {
    return (*(cfg)).rx_refill_buff_pool_size;
}

// source line 6182
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_set_rx_refill_buf_pool_size(mut cfg: *mut wlan_cfg_dp_soc_ctxt, mut size: i32) {
    (*(cfg)).rx_refill_buff_pool_size = size;
}

// source line 6200
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_is_swlm_enabled(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> bool {
    return ((*(cfg)).is_swlm_enabled) != 0;
}

// source line 6210
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_radio0_default_reo_get(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> u8 {
    return (*(cfg)).radio0_rx_default_reo;
}

// source line 6215
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_radio1_default_reo_get(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> u8 {
    return (*(cfg)).radio1_rx_default_reo;
}

// source line 6220
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_radio2_default_reo_get(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> u8 {
    return (*(cfg)).radio2_rx_default_reo;
}

// source line 6225
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_set_rxdma1_enable(mut cfg: *mut wlan_cfg_dp_soc_ctxt) {
    (*(cfg)).rxdma1_enable = ((1 as i32)) != 0;
}

// source line 6231
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_set_delay_mon_replenish(mut cfg: *mut wlan_cfg_dp_soc_ctxt, mut val: bool) {
    (*(cfg)).delay_mon_replenish = val;
}

// source line 6238
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_is_delay_mon_replenish(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> bool {
    return (*(cfg)).delay_mon_replenish;
}

// source line 6252
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_dp_soc_ctx_dump(mut cfg: *mut wlan_cfg_dp_soc_ctxt) {
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: DP CFG SoC ctx: delay_mon_replenish = %d\0".as_ptr()) as *const u8), ((b"wlan_cfg_dp_soc_ctx_dump\0".as_ptr()) as *const u8), (((*(cfg)).delay_mon_replenish) as i32));
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: reo_dst_ring_size = %d, delayed_replenish_entries = %d\0".as_ptr()) as *const u8), ((b"wlan_cfg_dp_soc_ctx_dump\0".as_ptr()) as *const u8), (*(cfg)).reo_dst_ring_size, (*(cfg)).delayed_replenish_entries);
}

// source line 6355
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_rx_pp_cfg(mut ctrl_psoc: *mut cdp_ctrl_objmgr_psoc, mut rx_pp_enabled: *mut bool, mut rx_buf_size: *mut u32) {
    (*(rx_pp_enabled)) = (*(cfg_psoc_get_values(((ctrl_psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_RX_BUFFER_RECYCLE_ENABLE_internal;
    (*(rx_buf_size)) = (*(cfg_psoc_get_values(((ctrl_psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_RX_BUFFER_SIZE_internal;
}

// source line 6365
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_prealloc_cfg(mut ctrl_psoc: *mut cdp_ctrl_objmgr_psoc, mut cfg: *mut wlan_dp_prealloc_cfg) {
    if (((!(!(ctrl_psoc).is_null()))) || ((!(!(cfg).is_null())))) {
        return;
    }
    (*(cfg)).num_reo_dst_ring_entries = (((*(cfg_psoc_get_values(((ctrl_psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_RX_DESTINATION_RING_internal) as i32);
    (*(cfg)).num_tx_ring_entries = (((*(cfg_psoc_get_values(((ctrl_psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_TX_RING_SIZE_internal) as i32);
    (*(cfg)).num_tx_comp_ring_entries = (((*(cfg_psoc_get_values(((ctrl_psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_TX_COMPL_RING_SIZE_internal) as i32);
    (*(cfg)).num_wbm_rel_ring_entries = (((*(cfg_psoc_get_values(((ctrl_psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_WBM_RELEASE_RING_internal) as i32);
    (*(cfg)).num_rxdma_err_dst_ring_entries = (((*(cfg_psoc_get_values(((ctrl_psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_RXDMA_ERR_DST_RING_internal) as i32);
    (*(cfg)).num_reo_exception_ring_entries = (((*(cfg_psoc_get_values(((ctrl_psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_REO_EXCEPTION_RING_internal) as i32);
    (*(cfg)).num_tx_desc = (((*(cfg_psoc_get_values(((ctrl_psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_TX_DESC_internal) as i32);
    (*(cfg)).num_tx_ext_desc = (((*(cfg_psoc_get_values(((ctrl_psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_TX_EXT_DESC_internal) as i32);
    (*(cfg)).num_rx_sw_desc = (((*(cfg_psoc_get_values(((ctrl_psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_RX_SW_DESC_NUM_internal) as i32);
    (*(cfg)).num_rxdma_buf_ring_entries = (((*(cfg_psoc_get_values(((ctrl_psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_RXDMA_BUF_RING_internal) as i32);
    (*(cfg)).num_rxdma_refill_ring_entries = (((*(cfg_psoc_get_values(((ctrl_psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_RXDMA_REFILL_RING_internal) as i32);
    (*(cfg)).num_reo_status_ring_entries = (((*(cfg_psoc_get_values(((ctrl_psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_REO_STATUS_RING_internal) as i32);
    (*(cfg)).num_mon_status_ring_entries = (((*(cfg_psoc_get_values(((ctrl_psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_RXDMA_MONITOR_STATUS_RING_internal) as i32);
    (*(cfg)).num_tx_mon_buf_ring_entries = (((*(cfg_psoc_get_values(((ctrl_psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_TX_MONITOR_BUF_RING_internal) as i32);
    (*(cfg)).num_tx_mon_dst_ring_entries = (((*(cfg_psoc_get_values(((ctrl_psoc) as *mut wlan_objmgr_psoc)))).__CFG_DP_TX_MONITOR_DST_RING_internal) as i32);
}

// source line 6407
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_dp_soc_rx_mon_buf_ring_size(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> u32 {
    return (*(cfg)).rx_mon_buf_ring_size;
}

// source line 6415
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_dp_soc_tx_mon_buf_ring_size(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> u32 {
    return (*(cfg)).tx_mon_buf_ring_size;
}

// source line 6423
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_rx_rel_ring_id(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> u8 {
    return (*(cfg)).rx_rel_wbm2sw_ring_id;
}

// source line 6429
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_set_rx_rel_ring_id(mut cfg: *mut wlan_cfg_dp_soc_ctxt, mut wbm2sw_ring_id: u8) {
    (*(cfg)).rx_rel_wbm2sw_ring_id = wbm2sw_ring_id;
}

// source line 6463
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_vdev_stats_hw_offload_config(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> bool {
    return ((0 as i32)) != 0;
}

// source line 6468
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_vdev_stats_hw_offload_timer(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> i32 {
    return (0 as i32);
}

// source line 6474
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_set_vdev_stats_hw_offload_config(mut cfg: *mut wlan_cfg_dp_soc_ctxt, mut val: bool) {
}

// source line 6519
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_sawf_config(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> bool {
    return ((0 as i32)) != 0;
}

// source line 6524
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_set_sawf_config(mut cfg: *mut wlan_cfg_dp_soc_ctxt, mut val: bool) {
}

// source line 6528
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_set_sawf_msduq_reclaim_config(mut cfg: *mut wlan_cfg_dp_soc_ctxt, mut val: bool) {
}

// source line 6533
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_sawf_msduq_reclaim_config(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> bool {
    return ((0 as i32)) != 0;
}

// source line 6539
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_sawf_msduq_reclaim_timer_val(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> i32 {
    return (0 as i32);
}

// source line 6544
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_sawf_mc_config(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> bool {
    return ((0 as i32)) != 0;
}

// source line 6549
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_sawf_msduq_tid_skid_config(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> bool {
    return ((0 as i32)) != 0;
}

// source line 6556
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_host2txmon_ring_mask(mut cfg: *mut wlan_cfg_dp_soc_ctxt, mut context: i32) -> i32 {
    return (((*((((&raw mut (*(cfg)).int_host2txmon_ring_mask)) as *mut u8)).wrapping_offset((context) as isize))) as i32);
}

// source line 6564
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_set_host2txmon_ring_mask(mut cfg: *mut wlan_cfg_dp_soc_ctxt, mut context: i32, mut mask: i32) {
    (*((((&raw mut (*(cfg)).int_host2txmon_ring_mask)) as *mut u8)).wrapping_offset((context) as isize)) = ((mask) as u8);
}

// source line 6584
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_set_txmon_hw_support(mut cfg: *mut wlan_cfg_dp_soc_ctxt, mut txmon_hw_support: bool) {
    (*(cfg)).txmon_hw_support = txmon_hw_support;
}

// source line 6590
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_txmon_hw_support(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> bool {
    return (*(cfg)).txmon_hw_support;
}

// source line 6597
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_napi_scale_factor(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> u8 {
    return (*(cfg)).napi_scale_factor;
}

// source line 6602
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_txmon_sw_peer_filtering(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> bool {
    return (*(cfg)).txmon_sw_peer_filtering;
}

// source line 6609
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_txmon_disable_hw_filter(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> bool {
    return (*(cfg)).txmon_disable_hw_filter;
}

// source line 6617
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_dp_soc_tx_mon_ring_fill_level(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> u32 {
    return (*(cfg)).tx_mon_ring_fill_level;
}

// source line 6625
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_pointer_timer_threshold_rx(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> u16 {
    return (*(cfg)).pointer_timer_threshold_rx;
}

// source line 6631
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_pointer_num_threshold_rx(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> u8 {
    return (*(cfg)).pointer_num_threshold_rx;
}

// source line 6636
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_special_frame_cfg(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> u32 {
    return (*(cfg)).special_frame_msk;
}

// source line 6641
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_set_ast_indication_disable(mut cfg: *mut wlan_cfg_dp_soc_ctxt, mut val: bool) {
    (*(cfg)).fw_ast_indication_disable = val;
}

// source line 6647
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_ast_indication_disable(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> bool {
    return (*(cfg)).fw_ast_indication_disable;
}

// source line 6658
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_dp_soc_dpdk_cfg(mut psoc: *mut cdp_ctrl_objmgr_psoc) -> i32 {
    return (0 as i32);
}

// source line 6665
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_dp_rx_buffer_recycle(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> bool {
    return (*(cfg)).dp_rx_buffer_recycle_enabled;
}

// source line 6676
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_rx_mon_wq_threshold(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> u8 {
    return (*(cfg)).rx_mon_wq_threshold;
}

// source line 6683
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_rx_mon_wq_depth(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> u8 {
    return (*(cfg)).rx_mon_wq_depth;
}

// source line 6690
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_rxmon_mgmt_linearization(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> bool {
    return (*(cfg)).rxmon_mgmt_linearization;
}

// source line 6703
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg_get_dp_tx_page_pool_enabled(mut cfg: *mut wlan_cfg_dp_soc_ctxt) -> bool {
    return ((0 as i32)) != 0;
}

