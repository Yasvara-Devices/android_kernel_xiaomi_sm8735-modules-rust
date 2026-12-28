// ===========================================================================
// LAYER 1: Module Core Logic — hal_wcn7750
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/hal/wifi3.0/wcn7750/hal_wcn7750.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_t15_hal_read32_mb"]
    fn hal_read32_mb(hal_soc: *mut hal_soc, offset: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_t15_hal_read32_mb_cmem"]
    fn hal_read32_mb_cmem(hal_soc: *mut hal_soc, offset: u32) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_t15_hal_rx_get_ppdu_id_be"]
    fn hal_rx_get_ppdu_id_be(buf: *mut u8) -> u32;
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_t15_hal_rx_print_pn_be"]
    fn hal_rx_print_pn_be(buf: *mut u8);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_t15_hal_write32_mb"]
    fn hal_write32_mb(hal_soc: *mut hal_soc, offset: u32, value: u32);
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c6_t15_hal_write32_mb_cmem"]
    fn hal_write32_mb_cmem(hal_soc: *mut hal_soc, offset: u32, value: u32);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    #[unsafe(no_mangle)]
    #[used(compiler)]
    pub static mut gwbm2sw_tx_comp_symbol: wbm2sw_completion_ring_tx = unsafe { core::mem::zeroed() };
    #[unsafe(no_mangle)]
    #[used(compiler)]
    pub static mut gwbm2sw_rx_comp_symbol: wbm2sw_completion_ring_rx = unsafe { core::mem::zeroed() };
    #[unsafe(no_mangle)]
    pub static mut hw_srng_table_7750: [hal_hw_srng_config; 28] = unsafe { { let mut __init: [hal_hw_srng_config; 28] = core::mem::zeroed();
__init[0].start_ring_id = (1 as i32);
__init[0].max_rings = (((8 as i32)) as u16);
__init[0].entry_size = (((8 as u64)) as u16);
__init[0].lmac_ring = (0 as u8);
__init[0].ring_dir = (((1 as i32)) as u32);
__init[0].nf_irq_support = ((1 as i32)) != 0;
__init[0].reg_start[0] = (((10716416 as i32)) as u32);
__init[0].reg_start[1] = (((10727496 as i32)) as u32);
__init[0].reg_size[0] = (((120 as i32)) as u16);
__init[0].reg_size[1] = (((8 as i32)) as u16);
__init[0].max_size = (((1048575 as i32)) as u32);
__init[1].start_ring_id = (0 as i32);
__init[1].max_rings = (((1 as i32)) as u16);
__init[1].entry_size = (((8 as u64)) as u16);
__init[1].lmac_ring = (0 as u8);
__init[1].ring_dir = (((1 as i32)) as u32);
__init[1].reg_start[0] = (((10717376 as i32)) as u32);
__init[1].reg_start[1] = (((10727560 as i32)) as u32);
__init[1].max_size = (((1048575 as i32)) as u32);
__init[2].start_ring_id = (16 as i32);
__init[2].max_rings = (((1 as i32)) as u16);
__init[2].entry_size = (((8 as u64)) as u16);
__init[2].lmac_ring = (0 as u8);
__init[2].ring_dir = (0 as u32);
__init[2].reg_start[0] = (((10715936 as i32)) as u32);
__init[2].reg_start[1] = (((10727464 as i32)) as u32);
__init[2].max_size = (((65535 as i32)) as u32);
__init[3].start_ring_id = (20 as i32);
__init[3].max_rings = (((1 as i32)) as u16);
__init[3].entry_size = (((10 as u64)) as u16);
__init[3].lmac_ring = (0 as u8);
__init[3].ring_dir = (0 as u32);
__init[3].reg_start[0] = (((10715816 as i32)) as u32);
__init[3].reg_start[1] = (((10727456 as i32)) as u32);
__init[3].max_size = (((65535 as i32)) as u32);
__init[4].start_ring_id = (21 as i32);
__init[4].max_rings = (((1 as i32)) as u16);
__init[4].entry_size = (((28 as u64)) as u16);
__init[4].lmac_ring = (0 as u8);
__init[4].ring_dir = (((1 as i32)) as u32);
__init[4].reg_start[0] = (((10717856 as i32)) as u32);
__init[4].reg_start[1] = (((10727592 as i32)) as u32);
__init[4].max_size = (((65535 as i32)) as u32);
__init[5].start_ring_id = (24 as i32);
__init[5].max_rings = (((5 as i32)) as u16);
__init[5].entry_size = (((8 as u64)) as u16);
__init[5].lmac_ring = (0 as u8);
__init[5].ring_dir = (0 as u32);
__init[5].reg_start[0] = (((10766616 as i32)) as u32);
__init[5].reg_start[1] = (((10772480 as i32)) as u32);
__init[5].reg_size[0] = (((120 as i32)) as u16);
__init[5].reg_size[1] = (((8 as i32)) as u16);
__init[5].max_size = (((1048575 as i32)) as u32);
__init[6].start_ring_id = (40 as i32);
__init[6].max_rings = (0 as u16);
__init[6].entry_size = (((8 as u64)) as u16);
__init[6].lmac_ring = (0 as u8);
__init[6].ring_dir = (0 as u32);
__init[6].reg_start[0] = (((10767216 as i32)) as u32);
__init[6].reg_start[1] = (((10772520 as i32)) as u32);
__init[6].max_size = (((1048575 as i32)) as u32);
__init[7].start_ring_id = (41 as i32);
__init[7].max_rings = (0 as u16);
__init[7].entry_size = (((8 as u64)) as u16);
__init[7].lmac_ring = (0 as u8);
__init[7].ring_dir = (((1 as i32)) as u32);
__init[7].reg_start[0] = (((10767696 as i32)) as u32);
__init[7].reg_start[1] = (((10772552 as i32)) as u32);
__init[7].max_size = (((65535 as i32)) as u32);
__init[8].start_ring_id = (64 as i32);
__init[8].max_rings = (((12 as i32)) as u16);
__init[8].entry_size = (((4 as u64)) as u16);
__init[8].lmac_ring = (0 as u8);
__init[8].ring_dir = (0 as u32);
__init[8].reg_start[0] = (((28835840 as i32)) as u32);
__init[8].reg_start[1] = (((28836864 as i32)) as u32);
__init[8].reg_size[0] = (((8192 as i32)) as u16);
__init[8].reg_size[1] = (((8192 as i32)) as u16);
__init[8].max_size = (((65535 as i32)) as u32);
__init[9].start_ring_id = (81 as i32);
__init[9].max_rings = (((12 as i32)) as u16);
__init[9].entry_size = (((2 as i32)) as u16);
__init[9].lmac_ring = (0 as u8);
__init[9].ring_dir = (0 as u32);
__init[9].reg_start[0] = (((28839936 as i32)) as u32);
__init[9].reg_start[1] = (((28840960 as i32)) as u32);
__init[9].reg_size[0] = (((8192 as i32)) as u16);
__init[9].reg_size[1] = (((8192 as i32)) as u16);
__init[9].max_size = (((65535 as i32)) as u32);
__init[10].start_ring_id = (100 as i32);
__init[10].max_rings = (((12 as i32)) as u16);
__init[10].entry_size = (((4 as u64)) as u16);
__init[10].lmac_ring = (0 as u8);
__init[10].ring_dir = (((1 as i32)) as u32);
__init[10].reg_start[0] = (((28840024 as i32)) as u32);
__init[10].reg_start[1] = (((28840968 as i32)) as u32);
__init[10].reg_size[0] = (((8192 as i32)) as u16);
__init[10].reg_size[1] = (((8192 as i32)) as u16);
__init[10].max_size = (((65535 as i32)) as u32);
__init[11].start_ring_id = (120 as i32);
__init[11].max_rings = (((1 as i32)) as u16);
__init[11].entry_size = (((2 as u64)) as u16);
__init[11].lmac_ring = (0 as u8);
__init[11].ring_dir = (0 as u32);
__init[11].reg_start[0] = (((10702140 as i32)) as u32);
__init[11].reg_start[1] = (((10711224 as i32)) as u32);
__init[11].max_size = (((1048575 as i32)) as u32);
__init[12].start_ring_id = (121 as i32);
__init[12].max_rings = (((1 as i32)) as u16);
__init[12].entry_size = (((8 as u64)) as u16);
__init[12].lmac_ring = (0 as u8);
__init[12].ring_dir = (0 as u32);
__init[12].reg_start[0] = (((10699644 as i32)) as u32);
__init[12].reg_start[1] = (((10711056 as i32)) as u32);
__init[12].max_size = (((65535 as i32)) as u32);
__init[13].start_ring_id = (128 as i32);
__init[13].max_rings = (((8 as i32)) as u16);
__init[13].entry_size = (((8 as u64)) as u16);
__init[13].lmac_ring = (0 as u8);
__init[13].ring_dir = (((1 as i32)) as u32);
__init[13].nf_irq_support = ((1 as i32)) != 0;
__init[13].reg_start[0] = (((10702344 as i32)) as u32);
__init[13].reg_start[1] = (((10711240 as i32)) as u32);
__init[13].reg_size[0] = (((120 as i32)) as u16);
__init[13].reg_size[1] = (((8 as i32)) as u16);
__init[13].max_size = (((1048575 as i32)) as u32);
__init[14].start_ring_id = (184 as i32);
__init[14].max_rings = (((3 as i32)) as u16);
__init[14].entry_size = (((2 as u64)) as u16);
__init[14].lmac_ring = (((1 as i32)) as u8);
__init[14].ring_dir = (0 as u32);
__init[14].max_size = (((65535 as i32)) as u32);
__init[15].start_ring_id = (190 as i32);
__init[15].max_rings = (((1 as i32)) as u16);
__init[15].entry_size = (((8 as u64)) as u16);
__init[15].lmac_ring = (((1 as i32)) as u8);
__init[15].ring_dir = (((1 as i32)) as u32);
__init[15].max_size = (((65535 as i32)) as u32);
__init[16].start_ring_id = (187 as i32);
__init[16].max_rings = (((1 as i32)) as u16);
__init[16].entry_size = (((2 as u64)) as u16);
__init[16].lmac_ring = (((1 as i32)) as u8);
__init[16].ring_dir = (0 as u32);
__init[16].max_size = (((65535 as i32)) as u32);
__init[17].start_ring_id = (188 as i32);
__init[17].max_rings = (((1 as i32)) as u16);
__init[17].entry_size = (((2 as u64)) as u16);
__init[17].lmac_ring = (((1 as i32)) as u8);
__init[17].ring_dir = (0 as u32);
__init[17].max_size = (((65535 as i32)) as u32);
__init[18].start_ring_id = (191 as i32);
__init[18].max_rings = (((1 as i32)) as u16);
__init[18].entry_size = (((8 as u64)) as u16);
__init[18].lmac_ring = (((1 as i32)) as u8);
__init[18].ring_dir = (((1 as i32)) as u32);
__init[18].max_size = (((65535 as i32)) as u32);
__init[19].start_ring_id = (192 as i32);
__init[19].max_rings = (((1 as i32)) as u16);
__init[19].entry_size = (((2 as u64)) as u16);
__init[19].lmac_ring = (((1 as i32)) as u8);
__init[19].ring_dir = (0 as u32);
__init[19].max_size = (((65535 as i32)) as u32);
__init[20].start_ring_id = (193 as i32);
__init[20].max_rings = (((2 as i32)) as u16);
__init[20].entry_size = (((2 as i32)) as u16);
__init[20].lmac_ring = (((1 as i32)) as u8);
__init[20].ring_dir = (0 as u32);
__init[20].max_size = (((65535 as i32)) as u32);
__init[21].start_ring_id = (0 as i32);
__init[22].start_ring_id = (0 as i32);
__init[23].start_ring_id = (0 as i32);
__init[24].start_ring_id = (0 as i32);
__init[25].start_ring_id = (0 as i32);
__init[26].start_ring_id = (0 as i32);
__init[27].start_ring_id = (0 as i32);
__init } };
}
pub use __globals::gwbm2sw_tx_comp_symbol;
pub use __globals::gwbm2sw_rx_comp_symbol;
pub use __globals::hw_srng_table_7750;

// source line 121
unsafe extern "C" fn hal_get_link_desc_size_7750() -> u32 {
    return (((128 as i32)) as u32);
}

// source line 135
unsafe extern "C" fn hal_rx_dump_msdu_end_tlv_7750(mut msduend: *mut core::ffi::c_void, mut dbg_level: u8) {
    let mut msdu_end: *mut rx_msdu_end_compact = ((msduend) as *mut rx_msdu_end_compact);
    { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((70 as i32)) as u32), ((dbg_level) as u32), ((b"%s: rx_msdu_end tlv (1/5)- rxpcu_mpdu_filter_in_category :%x sw_frame_group_id :%x reserved_0 :%x phy_ppdu_id :%x ip_hdr_chksum :%x reported_mpdu_length :%x reserved_1a :%x ipv6_options_crc :%x da_offset :%x sa_offset :%x da_offset_valid :%x sa_offset_valid :%x reserved_5a :%x l3_type :%x\0".as_ptr()) as *const u8), ((b"hal_rx_dump_msdu_end_tlv_7750\0".as_ptr()) as *const u8), ((rx_msdu_end_compact::__bf_get_rxpcu_mpdu_filter_in_category(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_sw_frame_group_id(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_reserved_0(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_phy_ppdu_id(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_ip_hdr_chksum(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_reported_mpdu_length(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_reserved_1a(((msdu_end) as *const rx_msdu_end_compact))) as i32), (*(msdu_end)).ipv6_options_crc, ((rx_msdu_end_compact::__bf_get_da_offset(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_sa_offset(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_da_offset_valid(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_sa_offset_valid(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_reserved_5a(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_l3_type(((msdu_end) as *const rx_msdu_end_compact))) as i32));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
    { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((70 as i32)) as u32), ((dbg_level) as u32), ((b"%s: rx_msdu_end tlv (2/5)- sa_sw_peer_id :%x sa_idx_timeout :%x da_idx_timeout :%x to_ds :%x tid :%x sa_is_valid :%x da_is_valid :%x da_is_mcbc :%x l3_header_padding :%x first_msdu :%x last_msdu :%x fr_ds :%x ip_chksum_fail_copy :%x sa_idx :%x da_idx_or_sw_peer_id :%x\0".as_ptr()) as *const u8), ((b"hal_rx_dump_msdu_end_tlv_7750\0".as_ptr()) as *const u8), ((rx_msdu_end_compact::__bf_get_sa_sw_peer_id(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_sa_idx_timeout(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_da_idx_timeout(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_to_ds(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_tid(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_sa_is_valid(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_da_is_valid(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_da_is_mcbc(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_l3_header_padding(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_first_msdu(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_last_msdu(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_fr_ds(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_ip_chksum_fail_copy(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_sa_idx(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_da_idx_or_sw_peer_id(((msdu_end) as *const rx_msdu_end_compact))) as i32));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
    { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((70 as i32)) as u32), ((dbg_level) as u32), ((b"%s: rx_msdu_end tlv (3/5)- msdu_drop :%x reo_destination_indication :%x flow_idx :%x use_ppe :%x vlan_ctag_stripped :%x vlan_stag_stripped :%x fragment_flag :%x fse_metadata :%x cce_metadata :%x tcp_udp_chksum :%x aggregation_count :%x flow_aggregation_continuation :%x fisa_timeout :%x tcp_udp_chksum_fail_copy :%x msdu_limit_error :%x flow_idx_timeout :%x flow_idx_invalid :%x cce_match :%x amsdu_parser_error :%x cumulative_ip_length :%x \0".as_ptr()) as *const u8), ((b"hal_rx_dump_msdu_end_tlv_7750\0".as_ptr()) as *const u8), ((rx_msdu_end_compact::__bf_get_msdu_drop(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_reo_destination_indication(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_flow_idx(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_use_ppe(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_vlan_ctag_stripped(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_vlan_stag_stripped(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_fragment_flag(((msdu_end) as *const rx_msdu_end_compact))) as i32), rx_msdu_end_compact::__bf_get_fse_metadata(((msdu_end) as *const rx_msdu_end_compact)), ((rx_msdu_end_compact::__bf_get_cce_metadata(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_tcp_udp_chksum(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_aggregation_count(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_flow_aggregation_continuation(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_fisa_timeout(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_tcp_udp_chksum_fail_copy(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_msdu_limit_error(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_flow_idx_timeout(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_flow_idx_invalid(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_cce_match(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_amsdu_parser_error(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_cumulative_ip_length(((msdu_end) as *const rx_msdu_end_compact))) as i32));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
    { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((70 as i32)) as u32), ((dbg_level) as u32), ((b"%s: rx_msdu_end tlv (4/5)- msdu_length :%x stbc :%x ipsec_esp :%x l3_offset :%x ipsec_ah :%x l4_offset :%x msdu_number :%x decap_format :%x ipv4_proto :%x ipv6_proto :%x tcp_proto :%x udp_proto :%x ip_frag :%x tcp_only_ack :%x da_is_bcast_mcast :%x toeplitz_hash_sel :%x ip_fixed_header_valid :%x ip_extn_header_valid :%x tcp_udp_header_valid :%x mesh_control_present :%x ldpc :%x ip4_protocol_ip6_next_header :%x user_rssi :%x pkt_type :%x sgi :%x rate_mcs :%x receive_bandwidth :%x reception_type :%x mimo_ss_bitmap :%x msdu_done_copy :%x flow_id_toeplitz :%x\0".as_ptr()) as *const u8), ((b"hal_rx_dump_msdu_end_tlv_7750\0".as_ptr()) as *const u8), ((rx_msdu_end_compact::__bf_get_msdu_length(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_stbc(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_ipsec_esp(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_l3_offset(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_ipsec_ah(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_l4_offset(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_msdu_number(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_decap_format(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_ipv4_proto(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_ipv6_proto(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_tcp_proto(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_udp_proto(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_ip_frag(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_tcp_only_ack(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_da_is_bcast_mcast(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_toeplitz_hash_sel(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_ip_fixed_header_valid(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_ip_extn_header_valid(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_tcp_udp_header_valid(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_mesh_control_present(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_ldpc(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_ip4_protocol_ip6_next_header(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_user_rssi(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_pkt_type(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_sgi(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_rate_mcs(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_receive_bandwidth(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_reception_type(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_mimo_ss_bitmap(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_msdu_done_copy(((msdu_end) as *const rx_msdu_end_compact))) as i32), rx_msdu_end_compact::__bf_get_flow_id_toeplitz(((msdu_end) as *const rx_msdu_end_compact)));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
    { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((70 as i32)) as u32), ((dbg_level) as u32), ((b"%s: rx_msdu_end tlv (5/5)- first_mpdu :%x reserved_30a :%x mcast_bcast :%x ast_index_not_found :%x ast_index_timeout :%x power_mgmt :%x non_qos :%x null_data :%x mgmt_type :%x ctrl_type :%x more_data :%x eosp :%x a_msdu_error :%x reserved_30b :%x order :%x wifi_parser_error :%x overflow_err :%x msdu_length_err :%x tcp_udp_chksum_fail :%x ip_chksum_fail :%x sa_idx_invalid :%x da_idx_invalid :%x amsdu_addr_mismatch :%x rx_in_tx_decrypt_byp :%x encrypt_required :%x directed :%x buffer_fragment :%x mpdu_length_err :%x tkip_mic_err :%x decrypt_err :%x unencrypted_frame_err :%x fcs_err :%x reserved_31a :%x decrypt_status_code :%x rx_bitmap_not_updated :%x reserved_31b :%x msdu_done :%x\0".as_ptr()) as *const u8), ((b"hal_rx_dump_msdu_end_tlv_7750\0".as_ptr()) as *const u8), ((rx_msdu_end_compact::__bf_get_first_mpdu(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_reserved_30a(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_mcast_bcast(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_ast_index_not_found(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_ast_index_timeout(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_power_mgmt(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_non_qos(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_null_data(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_mgmt_type(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_ctrl_type(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_more_data(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_eosp(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_a_msdu_error(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_reserved_30b(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_order(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_wifi_parser_error(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_overflow_err(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_msdu_length_err(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_tcp_udp_chksum_fail(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_ip_chksum_fail(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_sa_idx_invalid(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_da_idx_invalid(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_amsdu_addr_mismatch(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_rx_in_tx_decrypt_byp(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_encrypt_required(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_directed(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_buffer_fragment(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_mpdu_length_err(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_tkip_mic_err(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_decrypt_err(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_unencrypted_frame_err(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_fcs_err(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_reserved_31a(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_decrypt_status_code(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_rx_bitmap_not_updated(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_reserved_31b(((msdu_end) as *const rx_msdu_end_compact))) as i32), ((rx_msdu_end_compact::__bf_get_msdu_done(((msdu_end) as *const rx_msdu_end_compact))) as i32));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
}

// source line 399
#[inline(always)]
unsafe extern "C" fn hal_rx_dump_mpdu_start_tlv_7750(mut mpdustart: *mut core::ffi::c_void, mut dbg_level: u8) {
    let mut mpdu_info: *mut rx_mpdu_start_compact = ((mpdustart) as *mut rx_mpdu_start_compact);
    { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((70 as i32)) as u32), ((dbg_level) as u32), ((b"%s: rx_mpdu_start tlv (1/4) - pn_31_0:%x pn_63_32:%x pn_95_64:%x pn_127_96:%x peer_meta_data:%x mpdu_frame_control_valid:%x mpdu_duration_valid:%x mac_addr_ad1_valid:%x mac_addr_ad2_valid:%x mac_addr_ad3_valid:%x mac_addr_ad4_valid:%x mpdu_sequence_control_valid :%xmpdu_qos_control_valid:%x mpdu_ht_control_valid:%x frame_encryption_info_valid :%x\0".as_ptr()) as *const u8), ((b"hal_rx_dump_mpdu_start_tlv_7750\0".as_ptr()) as *const u8), rx_mpdu_start_compact::__bf_get_pn_31_0(((mpdu_info) as *const rx_mpdu_start_compact)), rx_mpdu_start_compact::__bf_get_pn_63_32(((mpdu_info) as *const rx_mpdu_start_compact)), rx_mpdu_start_compact::__bf_get_pn_95_64(((mpdu_info) as *const rx_mpdu_start_compact)), rx_mpdu_start_compact::__bf_get_pn_127_96(((mpdu_info) as *const rx_mpdu_start_compact)), rx_mpdu_start_compact::__bf_get_peer_meta_data(((mpdu_info) as *const rx_mpdu_start_compact)), ((rx_mpdu_start_compact::__bf_get_mpdu_frame_control_valid(((mpdu_info) as *const rx_mpdu_start_compact))) as i32), ((rx_mpdu_start_compact::__bf_get_mpdu_duration_valid(((mpdu_info) as *const rx_mpdu_start_compact))) as i32), ((rx_mpdu_start_compact::__bf_get_mac_addr_ad1_valid(((mpdu_info) as *const rx_mpdu_start_compact))) as i32), ((rx_mpdu_start_compact::__bf_get_mac_addr_ad2_valid(((mpdu_info) as *const rx_mpdu_start_compact))) as i32), ((rx_mpdu_start_compact::__bf_get_mac_addr_ad3_valid(((mpdu_info) as *const rx_mpdu_start_compact))) as i32), ((rx_mpdu_start_compact::__bf_get_mac_addr_ad4_valid(((mpdu_info) as *const rx_mpdu_start_compact))) as i32), ((rx_mpdu_start_compact::__bf_get_mpdu_sequence_control_valid(((mpdu_info) as *const rx_mpdu_start_compact))) as i32), ((rx_mpdu_start_compact::__bf_get_mpdu_qos_control_valid(((mpdu_info) as *const rx_mpdu_start_compact))) as i32), ((rx_mpdu_start_compact::__bf_get_mpdu_ht_control_valid(((mpdu_info) as *const rx_mpdu_start_compact))) as i32), ((rx_mpdu_start_compact::__bf_get_frame_encryption_info_valid(((mpdu_info) as *const rx_mpdu_start_compact))) as i32));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
    { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((70 as i32)) as u32), ((dbg_level) as u32), ((b"%s: rx_mpdu_start tlv (2/4) - mpdu_fragment_number:%x more_fragment_flag:%x reserved_11a:%x fr_ds:%x to_ds:%x encrypted:%x mpdu_retry:%x mpdu_sequence_number:%x key_id_octet:%x new_peer_entry:%x decrypt_needed:%x decap_type:%x rx_insert_vlan_c_tag_padding :%xrx_insert_vlan_s_tag_padding :%xstrip_vlan_c_tag_decap:%x strip_vlan_s_tag_decap:%x pre_delim_count:%x ampdu_flag:%x bar_frame:%x raw_mpdu:%x reserved_12:%x \0".as_ptr()) as *const u8), ((b"hal_rx_dump_mpdu_start_tlv_7750\0".as_ptr()) as *const u8), ((rx_mpdu_start_compact::__bf_get_mpdu_fragment_number(((mpdu_info) as *const rx_mpdu_start_compact))) as i32), ((rx_mpdu_start_compact::__bf_get_more_fragment_flag(((mpdu_info) as *const rx_mpdu_start_compact))) as i32), ((rx_mpdu_start_compact::__bf_get_reserved_11a(((mpdu_info) as *const rx_mpdu_start_compact))) as i32), ((rx_mpdu_start_compact::__bf_get_fr_ds(((mpdu_info) as *const rx_mpdu_start_compact))) as i32), ((rx_mpdu_start_compact::__bf_get_to_ds(((mpdu_info) as *const rx_mpdu_start_compact))) as i32), ((rx_mpdu_start_compact::__bf_get_encrypted(((mpdu_info) as *const rx_mpdu_start_compact))) as i32), ((rx_mpdu_start_compact::__bf_get_mpdu_retry(((mpdu_info) as *const rx_mpdu_start_compact))) as i32), ((rx_mpdu_start_compact::__bf_get_mpdu_sequence_number(((mpdu_info) as *const rx_mpdu_start_compact))) as i32), ((rx_mpdu_start_compact::__bf_get_key_id_octet(((mpdu_info) as *const rx_mpdu_start_compact))) as i32), ((rx_mpdu_start_compact::__bf_get_new_peer_entry(((mpdu_info) as *const rx_mpdu_start_compact))) as i32), ((rx_mpdu_start_compact::__bf_get_decrypt_needed(((mpdu_info) as *const rx_mpdu_start_compact))) as i32), ((rx_mpdu_start_compact::__bf_get_decap_type(((mpdu_info) as *const rx_mpdu_start_compact))) as i32), ((rx_mpdu_start_compact::__bf_get_rx_insert_vlan_c_tag_padding(((mpdu_info) as *const rx_mpdu_start_compact))) as i32), ((rx_mpdu_start_compact::__bf_get_rx_insert_vlan_s_tag_padding(((mpdu_info) as *const rx_mpdu_start_compact))) as i32), ((rx_mpdu_start_compact::__bf_get_strip_vlan_c_tag_decap(((mpdu_info) as *const rx_mpdu_start_compact))) as i32), ((rx_mpdu_start_compact::__bf_get_strip_vlan_s_tag_decap(((mpdu_info) as *const rx_mpdu_start_compact))) as i32), ((rx_mpdu_start_compact::__bf_get_pre_delim_count(((mpdu_info) as *const rx_mpdu_start_compact))) as i32), ((rx_mpdu_start_compact::__bf_get_ampdu_flag(((mpdu_info) as *const rx_mpdu_start_compact))) as i32), ((rx_mpdu_start_compact::__bf_get_bar_frame(((mpdu_info) as *const rx_mpdu_start_compact))) as i32), ((rx_mpdu_start_compact::__bf_get_raw_mpdu(((mpdu_info) as *const rx_mpdu_start_compact))) as i32), ((rx_mpdu_start_compact::__bf_get_reserved_12(((mpdu_info) as *const rx_mpdu_start_compact))) as i32));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
    { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((70 as i32)) as u32), ((dbg_level) as u32), ((b"%s: rx_mpdu_start tlv (3/4) - mpdu_length:%x first_mpdu:%x mcast_bcast:%x ast_index_not_found:%x ast_index_timeout:%x power_mgmt:%x non_qos:%x null_data:%x mgmt_type:%x ctrl_type:%x more_data:%x eosp:%x fragment_flag:%x order:%x u_apsd_trigger:%x encrypt_required:%x directed:%x amsdu_present:%x reserved_13:%x mpdu_frame_control_field:%x mpdu_duration_field:%x \0".as_ptr()) as *const u8), ((b"hal_rx_dump_mpdu_start_tlv_7750\0".as_ptr()) as *const u8), ((rx_mpdu_start_compact::__bf_get_mpdu_length(((mpdu_info) as *const rx_mpdu_start_compact))) as i32), ((rx_mpdu_start_compact::__bf_get_first_mpdu(((mpdu_info) as *const rx_mpdu_start_compact))) as i32), ((rx_mpdu_start_compact::__bf_get_mcast_bcast(((mpdu_info) as *const rx_mpdu_start_compact))) as i32), ((rx_mpdu_start_compact::__bf_get_ast_index_not_found(((mpdu_info) as *const rx_mpdu_start_compact))) as i32), ((rx_mpdu_start_compact::__bf_get_ast_index_timeout(((mpdu_info) as *const rx_mpdu_start_compact))) as i32), ((rx_mpdu_start_compact::__bf_get_power_mgmt(((mpdu_info) as *const rx_mpdu_start_compact))) as i32), ((rx_mpdu_start_compact::__bf_get_non_qos(((mpdu_info) as *const rx_mpdu_start_compact))) as i32), ((rx_mpdu_start_compact::__bf_get_null_data(((mpdu_info) as *const rx_mpdu_start_compact))) as i32), ((rx_mpdu_start_compact::__bf_get_mgmt_type(((mpdu_info) as *const rx_mpdu_start_compact))) as i32), ((rx_mpdu_start_compact::__bf_get_ctrl_type(((mpdu_info) as *const rx_mpdu_start_compact))) as i32), ((rx_mpdu_start_compact::__bf_get_more_data(((mpdu_info) as *const rx_mpdu_start_compact))) as i32), ((rx_mpdu_start_compact::__bf_get_eosp(((mpdu_info) as *const rx_mpdu_start_compact))) as i32), ((rx_mpdu_start_compact::__bf_get_fragment_flag(((mpdu_info) as *const rx_mpdu_start_compact))) as i32), ((rx_mpdu_start_compact::__bf_get_order(((mpdu_info) as *const rx_mpdu_start_compact))) as i32), ((rx_mpdu_start_compact::__bf_get_u_apsd_trigger(((mpdu_info) as *const rx_mpdu_start_compact))) as i32), ((rx_mpdu_start_compact::__bf_get_encrypt_required(((mpdu_info) as *const rx_mpdu_start_compact))) as i32), ((rx_mpdu_start_compact::__bf_get_directed(((mpdu_info) as *const rx_mpdu_start_compact))) as i32), ((rx_mpdu_start_compact::__bf_get_amsdu_present(((mpdu_info) as *const rx_mpdu_start_compact))) as i32), ((rx_mpdu_start_compact::__bf_get_reserved_13(((mpdu_info) as *const rx_mpdu_start_compact))) as i32), ((rx_mpdu_start_compact::__bf_get_mpdu_frame_control_field(((mpdu_info) as *const rx_mpdu_start_compact))) as i32), ((rx_mpdu_start_compact::__bf_get_mpdu_duration_field(((mpdu_info) as *const rx_mpdu_start_compact))) as i32));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
    { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((70 as i32)) as u32), ((dbg_level) as u32), ((b"%s: rx_mpdu_start tlv (4/4) - mac_addr_ad1_31_0:%x mac_addr_ad1_47_32:%x mac_addr_ad2_15_0:%x mac_addr_ad2_47_16:%x mac_addr_ad3_31_0:%x mac_addr_ad3_47_32:%x mpdu_sequence_control_field :%x\0".as_ptr()) as *const u8), ((b"hal_rx_dump_mpdu_start_tlv_7750\0".as_ptr()) as *const u8), rx_mpdu_start_compact::__bf_get_mac_addr_ad1_31_0(((mpdu_info) as *const rx_mpdu_start_compact)), ((rx_mpdu_start_compact::__bf_get_mac_addr_ad1_47_32(((mpdu_info) as *const rx_mpdu_start_compact))) as i32), ((rx_mpdu_start_compact::__bf_get_mac_addr_ad2_15_0(((mpdu_info) as *const rx_mpdu_start_compact))) as i32), rx_mpdu_start_compact::__bf_get_mac_addr_ad2_47_16(((mpdu_info) as *const rx_mpdu_start_compact)), rx_mpdu_start_compact::__bf_get_mac_addr_ad3_31_0(((mpdu_info) as *const rx_mpdu_start_compact)), ((rx_mpdu_start_compact::__bf_get_mac_addr_ad3_47_32(((mpdu_info) as *const rx_mpdu_start_compact))) as i32), ((rx_mpdu_start_compact::__bf_get_mpdu_sequence_control_field(((mpdu_info) as *const rx_mpdu_start_compact))) as i32));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
}

// source line 1097
#[inline(always)]
unsafe extern "C" fn hal_rx_peer_meta_data_get_7750(mut buf: *mut u8) -> u32 {
    let mut rx_pkt_tlvs: *mut rx_pkt_tlvs = ((buf) as *mut rx_pkt_tlvs);
    return rx_mpdu_start_compact::__bf_get_peer_meta_data((((&raw mut ((*(rx_pkt_tlvs)).mpdu_start_tlv).rx_mpdu_start)) as *const rx_mpdu_start_compact));
}

// source line 1112
#[inline(always)]
unsafe extern "C" fn hal_rx_hw_desc_get_ppduid_get_7750(mut rx_tlv_hdr: *mut core::ffi::c_void, mut rxdma_dst_ring_desc: *mut core::ffi::c_void) -> u32 {
    let mut reo_ent_desc: *mut reo_entrance_ring = ((rxdma_dst_ring_desc) as *mut reo_entrance_ring);
    return reo_entrance_ring::__bf_get_phy_ppdu_id(((reo_ent_desc) as *const reo_entrance_ring));
}

// source line 1127
#[inline(always)]
unsafe extern "C" fn hal_rx_mpdu_info_ampdu_flag_get_7750(mut buf: *mut u8) -> bool {
    let mut rx_pkt_tlvs: *mut rx_pkt_tlvs = ((buf) as *mut rx_pkt_tlvs);
    return (rx_mpdu_start_compact::__bf_get_ampdu_flag((((&raw mut ((*(rx_pkt_tlvs)).mpdu_start_tlv).rx_mpdu_start)) as *const rx_mpdu_start_compact))) != 0;
}

// source line 1141
#[inline(always)]
unsafe extern "C" fn hal_rx_tlv_l3_type_get_7750(mut buf: *mut u8) -> u32 {
    let mut rx_pkt_tlvs: *mut rx_pkt_tlvs = ((buf) as *mut rx_pkt_tlvs);
    return rx_msdu_end_compact::__bf_get_l3_type((((&raw mut ((*(rx_pkt_tlvs)).msdu_end_tlv).rx_msdu_end)) as *const rx_msdu_end_compact));
}

// source line 1158
#[inline(always)]
unsafe extern "C" fn hal_rx_priv_info_set_in_tlv_7750(mut buf: *mut u8, mut priv_data: *mut u8, mut len: u32) {
    let mut pkt_tlvs: *mut rx_pkt_tlvs = ((buf) as *mut rx_pkt_tlvs);
    let mut copy_len: u32 = (if ((len) > ((((4 as i32)) as u32))) { (((4 as i32)) as u32) } else { len });
    qdf_mem_copy((((((&raw mut (((*(pkt_tlvs)).msdu_end_tlv).rx_msdu_end).ipv6_options_crc)) as *mut u32)) as *mut core::ffi::c_void), ((priv_data) as *const core::ffi::c_void), copy_len);
}

// source line 1179
#[inline(always)]
unsafe extern "C" fn hal_rx_priv_info_get_from_tlv_7750(mut buf: *mut u8, mut priv_data: *mut u8, mut len: u32) {
    let mut pkt_tlvs: *mut rx_pkt_tlvs = ((buf) as *mut rx_pkt_tlvs);
    let mut copy_len: u32 = (if ((len) > ((((4 as i32)) as u32))) { (((4 as i32)) as u32) } else { len });
    qdf_mem_copy(((priv_data) as *mut core::ffi::c_void), (((((&raw mut (((*(pkt_tlvs)).msdu_end_tlv).rx_msdu_end).ipv6_options_crc)) as *mut u32)) as *const core::ffi::c_void), copy_len);
}

// source line 1200
#[inline(always)]
unsafe extern "C" fn hal_rx_tlv_get_freq_7750(mut buf: *mut u8) -> u32 {
    qdf_trace_msg((((70 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: sw_phy_meta_data is not subscribed\0".as_ptr()) as *const u8), ((b"hal_rx_tlv_get_freq_7750\0".as_ptr()) as *const u8));
    return (0 as u32);
}

// source line 1214
#[inline(always)]
unsafe extern "C" fn hal_rx_mpdu_start_sw_peer_id_get_7750(mut buf: *mut u8) -> u32 {
    qdf_trace_msg((((70 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: sw_peer_id is not subscribed\0".as_ptr()) as *const u8), ((b"hal_rx_mpdu_start_sw_peer_id_get_7750\0".as_ptr()) as *const u8));
    return (0 as u32);
}

// source line 1229
#[inline(always)]
unsafe extern "C" fn hal_rx_mpdu_start_tlv_tag_valid_7750(mut rx_tlv_hdr: *mut core::ffi::c_void) -> u8 {
    return (((1 as i32)) as u8);
}

// source line 1254
#[inline(always)]
unsafe extern "C" fn hal_rx_dump_pkt_hdr_tlv_7750(mut pkt_tlvs: *mut rx_pkt_tlvs, mut dbg_level: u8) {
}

// source line 1260
#[inline(always)]
unsafe extern "C" fn hal_register_rx_pkt_hdr_tlv_api_7750(mut hal_soc: *mut hal_soc) {
}

// source line 1264
unsafe extern "C" fn hal_rx_desc_get_80211_hdr_be(mut hw_desc_addr: *mut core::ffi::c_void) -> *mut u8 {
    { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((70 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No valid packet header\0".as_ptr()) as *const u8), ((b"hal_rx_desc_get_80211_hdr_be\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
}

// source line 1326
unsafe extern "C" fn hal_rx_dump_pkt_tlvs_7750(mut hal_soc_hdl: *mut hal_soc_handle, mut buf: *mut u8, mut dbg_level: u8) {
    let mut pkt_tlvs: *mut rx_pkt_tlvs = ((buf) as *mut rx_pkt_tlvs);
    let mut msdu_end: *mut rx_msdu_end_compact = (((&raw mut ((*(pkt_tlvs)).msdu_end_tlv).rx_msdu_end)) as *mut rx_msdu_end_compact);
    let mut mpdu_start: *mut rx_mpdu_start_compact = (((&raw mut ((*(pkt_tlvs)).mpdu_start_tlv).rx_mpdu_start)) as *mut rx_mpdu_start_compact);
    hal_rx_dump_msdu_end_tlv_7750(((msdu_end) as *mut core::ffi::c_void), dbg_level);
    hal_rx_dump_mpdu_start_tlv_7750(((mpdu_start) as *mut core::ffi::c_void), dbg_level);
    hal_rx_dump_pkt_hdr_tlv_7750(pkt_tlvs, dbg_level);
}

// source line 1362
#[inline(always)]
unsafe extern "C" fn hal_rx_get_mpdu_flags_from_tlv(mut mpdu_info: *mut rx_mpdu_start_compact) -> u32 {
    let mut mpdu_flags: u32 = (0 as u32);
    if (rx_mpdu_start_compact::__bf_get_fragment_flag(((mpdu_info) as *const rx_mpdu_start_compact))) != 0 {
        { let __old = mpdu_flags; let __nv = (__old | ((((1048576 as i32)) as u32))); mpdu_flags = __nv; __nv };
    }
    if (rx_mpdu_start_compact::__bf_get_mpdu_retry(((mpdu_info) as *const rx_mpdu_start_compact))) != 0 {
        { let __old = mpdu_flags; let __nv = (__old | ((((2097152 as i32)) as u32))); mpdu_flags = __nv; __nv };
    }
    if (rx_mpdu_start_compact::__bf_get_ampdu_flag(((mpdu_info) as *const rx_mpdu_start_compact))) != 0 {
        { let __old = mpdu_flags; let __nv = (__old | ((((4194304 as i32)) as u32))); mpdu_flags = __nv; __nv };
    }
    if (rx_mpdu_start_compact::__bf_get_raw_mpdu(((mpdu_info) as *const rx_mpdu_start_compact))) != 0 {
        { let __old = mpdu_flags; let __nv = (__old | ((((1073741824 as i32)) as u32))); mpdu_flags = __nv; __nv };
    }
    if (rx_mpdu_start_compact::__bf_get_mpdu_qos_control_valid(((mpdu_info) as *const rx_mpdu_start_compact))) != 0 {
        { let __old = mpdu_flags; let __nv = (__old | (((((-2147483648i128) as i32)) as u32))); mpdu_flags = __nv; __nv };
    }
    return mpdu_flags;
}

// source line 1394
unsafe extern "C" fn hal_rx_tlv_populate_mpdu_desc_info_7750(mut buf: *mut u8, mut mpdu_desc_info_hdl: *mut core::ffi::c_void) {
    let mut mpdu_desc_info: *mut hal_rx_mpdu_desc_info = ((mpdu_desc_info_hdl) as *mut hal_rx_mpdu_desc_info);
    let mut pkt_tlvs: *mut rx_pkt_tlvs = ((buf) as *mut rx_pkt_tlvs);
    let mut mpdu_info: *mut rx_mpdu_start_compact = (((&raw mut ((*(pkt_tlvs)).mpdu_start_tlv).rx_mpdu_start)) as *mut rx_mpdu_start_compact);
    (*(mpdu_desc_info)).mpdu_seq = ((rx_mpdu_start_compact::__bf_get_mpdu_sequence_number(((mpdu_info) as *const rx_mpdu_start_compact))) as u16);
    (*(mpdu_desc_info)).mpdu_flags = hal_rx_get_mpdu_flags_from_tlv(mpdu_info);
    (*(mpdu_desc_info)).peer_meta_data = rx_mpdu_start_compact::__bf_get_peer_meta_data(((mpdu_info) as *const rx_mpdu_start_compact));
    (*(mpdu_desc_info)).bar_frame = ((rx_mpdu_start_compact::__bf_get_bar_frame(((mpdu_info) as *const rx_mpdu_start_compact))) as u16);
}

// source line 1418
unsafe extern "C" fn hal_reo_status_get_header_7750(mut ring_desc: *mut hal_ring_desc, mut b: i32, mut h1: *mut core::ffi::c_void) {
    let mut d: *mut u32 = ((ring_desc) as *mut u32);
    let mut val1: u32 = (0 as u32);
    let mut h: *mut hal_reo_status_header = ((h1) as *mut hal_reo_status_header);
    { let __old = d; let __nv = __old.wrapping_offset(((1 as u64)) as isize); d = __nv; __nv };
    match ((b) as i128) {
        285 => '__kf_sw_1: {
            val1 = (*(d).wrapping_offset(((1 as i32)) as isize));
            break '__kf_sw_1;
        },
        286 => '__kf_sw_1: {
            val1 = (*(d).wrapping_offset(((1 as i32)) as isize));
            break '__kf_sw_1;
        },
        287 => '__kf_sw_1: {
            val1 = (*(d).wrapping_offset(((1 as i32)) as isize));
            break '__kf_sw_1;
        },
        288 => '__kf_sw_1: {
            val1 = (*(d).wrapping_offset(((1 as i32)) as isize));
            break '__kf_sw_1;
        },
        306 => '__kf_sw_1: {
            val1 = (*(d).wrapping_offset(((1 as i32)) as isize));
            break '__kf_sw_1;
        },
        307 => '__kf_sw_1: {
            val1 = (*(d).wrapping_offset(((1 as i32)) as isize));
            break '__kf_sw_1;
        },
        172 => '__kf_sw_1: {
            val1 = (*(d).wrapping_offset(((1 as i32)) as isize));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"ERROR: Unknown tlv\n\0".as_ptr()) as *const u8));
            break '__kf_sw_1;
        },
    }
    (*(h)).cmd_num = ((((val1) & ((((65535 as i32)) as u32)))) as u16);
    (*(h)).exec_time = ((((((val1) & ((((67043328 as i32)) as u32)))) >> (((16 as i32)) as u32))) as u16);
    (*(h)).status = ((((val1) & ((((201326592 as i32)) as u32)))) >> (((26 as i32)) as u32));
    match ((b) as i128) {
        285 => '__kf_sw_2: {
            val1 = (*(d).wrapping_offset(((2 as i32)) as isize));
            break '__kf_sw_2;
        },
        286 => '__kf_sw_2: {
            val1 = (*(d).wrapping_offset(((2 as i32)) as isize));
            break '__kf_sw_2;
        },
        287 => '__kf_sw_2: {
            val1 = (*(d).wrapping_offset(((2 as i32)) as isize));
            break '__kf_sw_2;
        },
        288 => '__kf_sw_2: {
            val1 = (*(d).wrapping_offset(((2 as i32)) as isize));
            break '__kf_sw_2;
        },
        306 => '__kf_sw_2: {
            val1 = (*(d).wrapping_offset(((2 as i32)) as isize));
            break '__kf_sw_2;
        },
        307 => '__kf_sw_2: {
            val1 = (*(d).wrapping_offset(((2 as i32)) as isize));
            break '__kf_sw_2;
        },
        172 => '__kf_sw_2: {
            val1 = (*(d).wrapping_offset(((2 as i32)) as isize));
            break '__kf_sw_2;
        },
        _ => '__kf_sw_2: {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"ERROR: Unknown tlv\n\0".as_ptr()) as *const u8));
            break '__kf_sw_2;
        },
    }
    (*(h)).tstamp = ((val1) & ((4294967295 as u32)));
}

// source line 1514
unsafe extern "C" fn hal_rx_msdu0_buffer_addr_lsb_7750(mut link_desc_va: *mut core::ffi::c_void) -> *mut core::ffi::c_void {
    return (((((((link_desc_va) as *mut u8)) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((32 as i32)) as isize) as *mut core::ffi::c_void);
}

// source line 1520
unsafe extern "C" fn hal_rx_msdu_desc_info_ptr_get_7750(mut msdu0: *mut core::ffi::c_void) -> *mut core::ffi::c_void {
    return (((((((msdu0) as *mut u8)) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((8 as i32)) as isize) as *mut core::ffi::c_void);
}

// source line 1526
unsafe extern "C" fn hal_ent_mpdu_desc_info_7750(mut ent_ring_desc: *mut core::ffi::c_void) -> *mut core::ffi::c_void {
    return (((((((ent_ring_desc) as *mut u8)) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((8 as i32)) as isize) as *mut core::ffi::c_void);
}

// source line 1532
unsafe extern "C" fn hal_dst_mpdu_desc_info_7750(mut dst_ring_desc: *mut core::ffi::c_void) -> *mut core::ffi::c_void {
    return (((((((dst_ring_desc) as *mut u8)) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((8 as i32)) as isize) as *mut core::ffi::c_void);
}

// source line 1543
unsafe extern "C" fn hal_rx_get_tlv_7750(mut rx_tlv: *mut core::ffi::c_void) -> u8 {
    return ((((((core::ptr::read_volatile(((((rx_tlv) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) as *const u32)) & ((((224 as i32)) as u32)))) >> (((5 as i32)) as u32))) as u8);
}

// source line 1555
unsafe extern "C" fn hal_rx_phy_legacy_get_rssi_7750(mut buf: *mut u8) -> i8 {
    return ((((core::ptr::read_volatile(((((buf) as *mut u32)).wrapping_offset(((41 as i32)) as isize)) as *const u32)) & ((((255 as i32)) as u32)))) as i8);
}

// source line 1569
unsafe extern "C" fn hal_rx_proc_phyrx_other_receive_info_tlv_7750(mut rx_tlv_hdr: *mut core::ffi::c_void, mut ppdu_info_handle: *mut core::ffi::c_void) {
    let mut tlv_tag: u32 = 0 as u32;
    let mut tlv_len: u32 = 0 as u32;
    let mut temp_len: u32 = 0 as u32;
    let mut other_tlv_len: u32 = 0 as u32;
    let mut other_tlv_tag: u32 = 0 as u32;
    let mut rx_tlv: *mut core::ffi::c_void = (((((rx_tlv_hdr) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) as *mut core::ffi::c_void);
    let mut other_tlv_hdr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut other_tlv: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    tlv_tag = (((((*(((rx_tlv_hdr) as *mut u32)))) & ((((1022 as i32)) as u32)))) >> (((1 as i32)) as u32));
    tlv_len = (((((*(((rx_tlv_hdr) as *mut u32)))) & ((((4193280 as i32)) as u32)))) >> (((10 as i32)) as u32));
    temp_len = (0 as u32);
    other_tlv_hdr = (((rx_tlv) as *mut u8).wrapping_offset(((4 as i32)) as isize) as *mut core::ffi::c_void);
    other_tlv_tag = (((((*(((other_tlv_hdr) as *mut u32)))) & ((((1022 as i32)) as u32)))) >> (((1 as i32)) as u32));
    other_tlv_len = (((((*(((other_tlv_hdr) as *mut u32)))) & ((((4193280 as i32)) as u32)))) >> (((10 as i32)) as u32));
    { let __old = temp_len; let __nv = __old.wrapping_add(other_tlv_len); temp_len = __nv; __nv };
    other_tlv = (((other_tlv_hdr) as *mut u8).wrapping_offset(((4 as i32)) as isize) as *mut core::ffi::c_void);
    match ((other_tlv_tag) as i128) {
        _ => '__kf_sw_1: {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((70 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unhandled TLV type: %d, TLV len:%d\0".as_ptr()) as *const u8), ((b"hal_rx_proc_phyrx_other_receive_info_tlv_7750\0".as_ptr()) as *const u8), other_tlv_tag, other_tlv_len);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            break '__kf_sw_1;
        },
    }
}

// source line 1606
unsafe extern "C" fn hal_reo_config_7750(mut soc: *mut hal_soc, mut reg_val: u32, mut reo_params: *mut hal_reo_params) {
    {
        { let __old = reg_val; let __nv = (__old & ((((!((12 as i32)))) as u32))); reg_val = __nv; __nv };
        { let __old = reg_val; let __nv = (__old | ((((12 as i32)) as u32))); reg_val = __nv; __nv };
        hal_write32_mb(soc, (((10715136 as i32)) as u32), reg_val);
        reg_val = hal_read32_mb(soc, (((10718112 as i32)) as u32));
        { let __old = reg_val; let __nv = (__old & ((((!((1966080 as i32)))) as u32))); reg_val = __nv; __nv };
        { let __old = reg_val; let __nv = (__old | ((((((((((*(reo_params)).frag_dst_ring) as i32)) << (((17 as i32)) as u32))) & ((1966080 as i32)))) as u32))); reg_val = __nv; __nv };
        { let __old = reg_val; let __nv = (__old & (((((-31457281i128) as i32)) as u32))); reg_val = __nv; __nv };
        hal_write32_mb(soc, (((10718112 as i32)) as u32), reg_val);
    }
}

// source line 1620
unsafe extern "C" fn hal_rx_msdu_desc_info_get_ptr_7750(mut msdu_details_ptr: *mut core::ffi::c_void) -> *mut core::ffi::c_void {
    return (((((((msdu_details_ptr) as *mut u8)).wrapping_offset(((8 as i32)) as isize)) as *mut rx_msdu_desc_info)) as *mut core::ffi::c_void);
}

// source line 1632
unsafe extern "C" fn hal_rx_link_desc_msdu0_ptr_7750(mut link_desc: *mut core::ffi::c_void) -> *mut core::ffi::c_void {
    return (((((((link_desc) as *mut u8)).wrapping_offset(((32 as i32)) as isize)) as *mut rx_msdu_details)) as *mut core::ffi::c_void);
}

// source line 1648
#[inline(always)]
unsafe extern "C" fn hal_get_window_address_7750(mut hal_soc: *mut hal_soc, mut addr: *mut core::ffi::c_void) -> *mut core::ffi::c_void {
    let mut offset: u32 = 0 as u32;
    let mut window: u32 = 0 as u32;
    let mut scale: u8 = 0 as u8;
    offset = (((((((addr) as usize as isize).wrapping_sub(((*(hal_soc)).dev_base_addr) as usize as isize))) as i64)) as u32);
    window = ((((offset) >> (((19 as i32)) as u32))) & ((((63 as i32)) as u32)));
    match ((window) as i128) {
        20 => '__kf_sw_1: {
            scale = (((1 as i32)) as u8);
            break '__kf_sw_1;
        },
        55 => '__kf_sw_1: {
            scale = (((2 as i32)) as u8);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            scale = (((3 as i32)) as u8);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ERROR: Accessing Wrong register\n\0".as_ptr()) as *const u8), ((b"hal_get_window_address_7750\0".as_ptr()) as *const u8));
            {
                {
                    { {
}
_printk(((b"\x013Assertion failed! %s:%s %s:%d\n\0".as_ptr()) as *const u8), ((b"0\0".as_ptr()) as *mut u8), ((b"hal_get_window_address_7750\0".as_ptr()) as *const u8), ((b"cmn/hal/wifi3.0/wcn7750/hal_wcn7750.c\0".as_ptr()) as *mut u8), (1672 as i32)) };
                    dump_stack();
                    {
                        {
                        }
                    }
                }
            }
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        },
    }
    return (((((((*(hal_soc)).dev_base_addr) as *mut u8).wrapping_offset((((((scale) as i32)).wrapping_mul((524288 as i32)))) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((offset) & ((((524287 as i32)) as u32)))) as isize) as *mut core::ffi::c_void);
}

// source line 1688
unsafe extern "C" fn hal_reo_set_err_dst_remap_7750(mut hal_soc: *mut core::ffi::c_void) {
    let mut dst_remap_ix0: u32 = (0 as u32);
    let mut dst_remap_ix1: u32 = (0 as u32);
    hal_write32_mb(((hal_soc) as *mut hal_soc), (((10715192 as i32)) as u32), dst_remap_ix0);
    qdf_trace_msg((((70 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: HWIO_REO_R0_ERROR_DESTINATION_MAPPING_IX_0 0x%x\0".as_ptr()) as *const u8), ((b"hal_reo_set_err_dst_remap_7750\0".as_ptr()) as *const u8), hal_read32_mb(((hal_soc) as *mut hal_soc), (((10715192 as i32)) as u32)));
    hal_write32_mb(((hal_soc) as *mut hal_soc), (((10715196 as i32)) as u32), dst_remap_ix1);
    qdf_trace_msg((((70 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: HWIO_REO_R0_ERROR_DESTINATION_MAPPING_IX_1 0x%x\0".as_ptr()) as *const u8), ((b"hal_reo_set_err_dst_remap_7750\0".as_ptr()) as *const u8), hal_read32_mb(((hal_soc) as *mut hal_soc), (((10715196 as i32)) as u32)));
}

// source line 1743
unsafe extern "C" fn hal_reo_enable_pn_in_dest_7750(mut hal_soc: *mut core::ffi::c_void) -> u8 {
    hal_write32_mb(((hal_soc) as *mut hal_soc), (((10715240 as i32)) as u32), (((1 as i32)) as u32));
    return (((1 as i32)) as u8);
}

// source line 1761
unsafe extern "C" fn hal_rx_flow_setup_fse_7750(mut rx_fst: *mut u8, mut table_offset: u32, mut rx_flow: *mut u8) -> *mut core::ffi::c_void {
    let mut fst: *mut hal_rx_fst = ((rx_fst) as *mut hal_rx_fst);
    let mut flow: *mut hal_rx_flow = ((rx_flow) as *mut hal_rx_flow);
    let mut fse: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut fse_valid: bool = false;
    if ((table_offset) >= ((((*(fst)).max_entries) as u32))) {
        qdf_trace_msg((((63 as i32)) as u32), (((2 as i32)) as u32), ((b"HAL FSE table offset %u exceeds max entries %u\0".as_ptr()) as *const u8), table_offset, (((*(fst)).max_entries) as i32));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    fse = ((*(fst)).base_vaddr).wrapping_offset((((table_offset).wrapping_mul((((64 as i32)) as u32)))) as isize);
    fse_valid = ((((((*((((fse).wrapping_offset(((36 as i32)) as isize)) as *mut u32)))) & ((((256 as i32)) as u32)))) >> (((8 as i32)) as u32))) != 0;
    if fse_valid {
        qdf_trace_msg((((63 as i32)) as u32), (((8 as i32)) as u32), ((b"HAL FSE %pK already valid\0".as_ptr()) as *const u8), fse);
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    (*((((fse).wrapping_offset(((0 as i32)) as isize)) as *mut u32))) = ((((*(flow)).tuple_info).src_ip_127_96) & ((4294967295 as u32)));
    (*((((fse).wrapping_offset(((4 as i32)) as isize)) as *mut u32))) = ((((*(flow)).tuple_info).src_ip_95_64) & ((4294967295 as u32)));
    (*((((fse).wrapping_offset(((8 as i32)) as isize)) as *mut u32))) = ((((*(flow)).tuple_info).src_ip_63_32) & ((4294967295 as u32)));
    (*((((fse).wrapping_offset(((12 as i32)) as isize)) as *mut u32))) = ((((*(flow)).tuple_info).src_ip_31_0) & ((4294967295 as u32)));
    (*((((fse).wrapping_offset(((16 as i32)) as isize)) as *mut u32))) = ((((*(flow)).tuple_info).dest_ip_127_96) & ((4294967295 as u32)));
    (*((((fse).wrapping_offset(((20 as i32)) as isize)) as *mut u32))) = ((((*(flow)).tuple_info).dest_ip_95_64) & ((4294967295 as u32)));
    (*((((fse).wrapping_offset(((24 as i32)) as isize)) as *mut u32))) = ((((*(flow)).tuple_info).dest_ip_63_32) & ((4294967295 as u32)));
    (*((((fse).wrapping_offset(((28 as i32)) as isize)) as *mut u32))) = ((((*(flow)).tuple_info).dest_ip_31_0) & ((4294967295 as u32)));
    {
        let mut val: u32 = 0 as u32;
        let mut desc_: *mut u8 = fse;
        val = (*((((desc_).wrapping_offset(((32 as i32)) as isize)) as *mut u32)));
        { let __old = val; let __nv = (__old & ((!((4294901760 as u32))))); val = __nv; __nv };
        (*((((desc_).wrapping_offset(((32 as i32)) as isize)) as *mut u32))) = val;
    }
    { let __lp = ((((fse).wrapping_offset(((32 as i32)) as isize)) as *mut u32)) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((((((*(flow)).tuple_info).dest_port) as i32)) << (((16 as i32)) as u32))) as u32)) & ((4294901760 as u32))))); *__lp = __nv; __nv };
    {
        let mut val: u32 = 0 as u32;
        let mut desc_: *mut u8 = fse;
        val = (*((((desc_).wrapping_offset(((32 as i32)) as isize)) as *mut u32)));
        { let __old = val; let __nv = (__old & ((((!((65535 as i32)))) as u32))); val = __nv; __nv };
        (*((((desc_).wrapping_offset(((32 as i32)) as isize)) as *mut u32))) = val;
    }
    { let __lp = ((((fse).wrapping_offset(((32 as i32)) as isize)) as *mut u32)) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((((*(flow)).tuple_info).src_port) as i32)) & ((65535 as i32)))) as u32))); *__lp = __nv; __nv };
    {
        let mut val: u32 = 0 as u32;
        let mut desc_: *mut u8 = fse;
        val = (*((((desc_).wrapping_offset(((36 as i32)) as isize)) as *mut u32)));
        { let __old = val; let __nv = (__old & ((((!((255 as i32)))) as u32))); val = __nv; __nv };
        (*((((desc_).wrapping_offset(((36 as i32)) as isize)) as *mut u32))) = val;
    }
    { let __lp = ((((fse).wrapping_offset(((36 as i32)) as isize)) as *mut u32)) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((((*(flow)).tuple_info).l4_protocol) as i32)) & ((255 as i32)))) as u32))); *__lp = __nv; __nv };
    {
        let mut val: u32 = 0 as u32;
        let mut desc_: *mut u8 = fse;
        val = (*((((desc_).wrapping_offset(((36 as i32)) as isize)) as *mut u32)));
        { let __old = val; let __nv = (__old & ((!((3221225472 as u32))))); val = __nv; __nv };
        (*((((desc_).wrapping_offset(((36 as i32)) as isize)) as *mut u32))) = val;
    }
    { let __lp = ((((fse).wrapping_offset(((36 as i32)) as isize)) as *mut u32)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((*(flow)).reo_destination_handler) as i32)) << (((30 as i32)) as u32))) as u32)) & ((3221225472 as u32))))); *__lp = __nv; __nv };
    {
        let mut val: u32 = 0 as u32;
        let mut desc_: *mut u8 = fse;
        val = (*((((desc_).wrapping_offset(((36 as i32)) as isize)) as *mut u32)));
        { let __old = val; let __nv = (__old & ((((!((256 as i32)))) as u32))); val = __nv; __nv };
        (*((((desc_).wrapping_offset(((36 as i32)) as isize)) as *mut u32))) = val;
    }
    { let __lp = ((((fse).wrapping_offset(((36 as i32)) as isize)) as *mut u32)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((256 as i32)) as u32))); *__lp = __nv; __nv };
    {
        let mut val: u32 = 0 as u32;
        let mut desc_: *mut u8 = fse;
        val = (*((((desc_).wrapping_offset(((40 as i32)) as isize)) as *mut u32)));
        { let __old = val; let __nv = (__old & ((!((4294967295 as u32))))); val = __nv; __nv };
        (*((((desc_).wrapping_offset(((40 as i32)) as isize)) as *mut u32))) = val;
    }
    (*((((fse).wrapping_offset(((40 as i32)) as isize)) as *mut u32))) = (((*(flow)).fse_metadata) & ((4294967295 as u32)));
    {
        let mut val: u32 = 0 as u32;
        let mut desc_: *mut u8 = fse;
        val = (*((((desc_).wrapping_offset(((36 as i32)) as isize)) as *mut u32)));
        { let __old = val; let __nv = (__old & ((((!((520093696 as i32)))) as u32))); val = __nv; __nv };
        (*((((desc_).wrapping_offset(((36 as i32)) as isize)) as *mut u32))) = val;
    }
    { let __lp = ((((fse).wrapping_offset(((36 as i32)) as isize)) as *mut u32)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((*(flow)).reo_destination_indication) as i32)) << (((24 as i32)) as u32))) & ((520093696 as i32)))) as u32))); *__lp = __nv; __nv };
    {
        let mut val: u32 = 0 as u32;
        let mut desc_: *mut u8 = fse;
        val = (*((((desc_).wrapping_offset(((36 as i32)) as isize)) as *mut u32)));
        { let __old = val; let __nv = (__old & ((((!((7680 as i32)))) as u32))); val = __nv; __nv };
        (*((((desc_).wrapping_offset(((36 as i32)) as isize)) as *mut u32))) = val;
    }
    {
        let mut val: u32 = 0 as u32;
        let mut desc_: *mut u8 = fse;
        val = (*((((desc_).wrapping_offset(((36 as i32)) as isize)) as *mut u32)));
        { let __old = val; let __nv = (__old & ((((!((536870912 as i32)))) as u32))); val = __nv; __nv };
        (*((((desc_).wrapping_offset(((36 as i32)) as isize)) as *mut u32))) = val;
    }
    {
        let mut val: u32 = 0 as u32;
        let mut desc_: *mut u8 = fse;
        val = (*((((desc_).wrapping_offset(((44 as i32)) as isize)) as *mut u32)));
        { let __old = val; let __nv = (__old & ((!((4294967040 as u32))))); val = __nv; __nv };
        (*((((desc_).wrapping_offset(((44 as i32)) as isize)) as *mut u32))) = val;
    }
    {
        let mut val: u32 = 0 as u32;
        let mut desc_: *mut u8 = fse;
        val = (*((((desc_).wrapping_offset(((48 as i32)) as isize)) as *mut u32)));
        { let __old = val; let __nv = (__old & ((!((4294967295 as u32))))); val = __nv; __nv };
        (*((((desc_).wrapping_offset(((48 as i32)) as isize)) as *mut u32))) = val;
    }
    {
        let mut val: u32 = 0 as u32;
        let mut desc_: *mut u8 = fse;
        val = (*((((desc_).wrapping_offset(((52 as i32)) as isize)) as *mut u32)));
        { let __old = val; let __nv = (__old & ((!((4294967295 as u32))))); val = __nv; __nv };
        (*((((desc_).wrapping_offset(((52 as i32)) as isize)) as *mut u32))) = val;
    }
    return ((fse) as *mut core::ffi::c_void);
}

// source line 1874
unsafe extern "C" fn hal_rx_flow_setup_cmem_fse_7750(mut hal_soc: *mut hal_soc, mut cmem_ba: u32, mut table_offset: u32, mut rx_flow: *mut u8) -> u32 {
    let mut flow: *mut hal_rx_flow = ((rx_flow) as *mut hal_rx_flow);
    let mut fse_offset: u32 = 0 as u32;
    let mut value: u32 = 0 as u32;
    fse_offset = ((cmem_ba).wrapping_add(((table_offset).wrapping_mul((((64 as i32)) as u32)))));
    hal_write32_mb_cmem(hal_soc, ((fse_offset).wrapping_add((((36 as i32)) as u32))), (0 as u32));
    value = ((((*(flow)).tuple_info).src_ip_127_96) & ((4294967295 as u32)));
    hal_write32_mb_cmem(hal_soc, fse_offset, value);
    value = ((((*(flow)).tuple_info).src_ip_95_64) & ((4294967295 as u32)));
    hal_write32_mb_cmem(hal_soc, ((fse_offset).wrapping_add((((4 as i32)) as u32))), value);
    value = ((((*(flow)).tuple_info).src_ip_63_32) & ((4294967295 as u32)));
    hal_write32_mb_cmem(hal_soc, ((fse_offset).wrapping_add((((8 as i32)) as u32))), value);
    value = ((((*(flow)).tuple_info).src_ip_31_0) & ((4294967295 as u32)));
    hal_write32_mb_cmem(hal_soc, ((fse_offset).wrapping_add((((12 as i32)) as u32))), value);
    value = ((((*(flow)).tuple_info).dest_ip_127_96) & ((4294967295 as u32)));
    hal_write32_mb_cmem(hal_soc, ((fse_offset).wrapping_add((((16 as i32)) as u32))), value);
    value = ((((*(flow)).tuple_info).dest_ip_95_64) & ((4294967295 as u32)));
    hal_write32_mb_cmem(hal_soc, ((fse_offset).wrapping_add((((20 as i32)) as u32))), value);
    value = ((((*(flow)).tuple_info).dest_ip_63_32) & ((4294967295 as u32)));
    hal_write32_mb_cmem(hal_soc, ((fse_offset).wrapping_add((((24 as i32)) as u32))), value);
    value = ((((*(flow)).tuple_info).dest_ip_31_0) & ((4294967295 as u32)));
    hal_write32_mb_cmem(hal_soc, ((fse_offset).wrapping_add((((28 as i32)) as u32))), value);
    value = (((0 as u32)) | (((((((((((*(flow)).tuple_info).dest_port) as i32)) << (((16 as i32)) as u32))) as u32)) & ((4294901760 as u32)))));
    { let __old = value; let __nv = (__old | (((((((((*(flow)).tuple_info).src_port) as i32)) & ((65535 as i32)))) as u32))); value = __nv; __nv };
    hal_write32_mb_cmem(hal_soc, ((fse_offset).wrapping_add((((32 as i32)) as u32))), value);
    value = (((*(flow)).fse_metadata) & ((4294967295 as u32)));
    hal_write32_mb_cmem(hal_soc, ((fse_offset).wrapping_add((((40 as i32)) as u32))), value);
    hal_write32_mb_cmem(hal_soc, ((fse_offset).wrapping_add((((44 as i32)) as u32))), (0 as u32));
    hal_write32_mb_cmem(hal_soc, ((fse_offset).wrapping_add((((48 as i32)) as u32))), (0 as u32));
    hal_write32_mb_cmem(hal_soc, ((fse_offset).wrapping_add((((52 as i32)) as u32))), (0 as u32));
    value = (((((0 as i32)) | (((((((*(flow)).tuple_info).l4_protocol) as i32)) & ((255 as i32)))))) as u32);
    { let __old = value; let __nv = (__old | ((((((((((*(flow)).reo_destination_handler) as i32)) << (((30 as i32)) as u32))) as u32)) & ((3221225472 as u32))))); value = __nv; __nv };
    { let __old = value; let __nv = (__old | ((((((((((*(flow)).reo_destination_indication) as i32)) << (((24 as i32)) as u32))) & ((520093696 as i32)))) as u32))); value = __nv; __nv };
    { let __old = value; let __nv = (__old | ((((256 as i32)) as u32))); value = __nv; __nv };
    hal_write32_mb_cmem(hal_soc, ((fse_offset).wrapping_add((((36 as i32)) as u32))), value);
    return fse_offset;
}

// source line 1968
unsafe extern "C" fn hal_rx_flow_get_cmem_fse_ts_7750(mut hal_soc: *mut hal_soc, mut fse_offset: u32) -> u32 {
    return hal_read32_mb_cmem(hal_soc, ((fse_offset).wrapping_add((((52 as i32)) as u32))));
}

// source line 1985
unsafe extern "C" fn hal_rx_flow_get_cmem_fse_7750(mut hal_soc: *mut hal_soc, mut fse_offset: u32, mut fse: *mut u32, mut len: u64) {
    let mut i: i32 = 0 as i32;
    if ((len) != ((((64 as i32)) as u64))) {
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((16 as i32)))) { break '__kf_loop_1; }
            (*(fse).wrapping_offset((i) as isize)) = hal_read32_mb_cmem(hal_soc, ((fse_offset).wrapping_add(((((i).wrapping_mul((4 as i32)))) as u32))));
        }
    }
}

// source line 1998
unsafe extern "C" fn hal_compute_reo_remap_ix2_ix3_7750(mut ring_map: *mut u32, mut num_rings: u32, mut remap1: *mut u32, mut remap2: *mut u32) {
    match ((num_rings) as i128) {
        4 => '__kf_sw_1: {
            (*(remap1)) = (((((((((((((((*(ring_map).wrapping_offset(((0 as i32)) as isize))) | ((((*(ring_map).wrapping_offset(((1 as i32)) as isize))) << (((4 as i32)) as u32))))) | ((((*(ring_map).wrapping_offset(((2 as i32)) as isize))) << (((8 as i32)) as u32))))) | ((((*(ring_map).wrapping_offset(((3 as i32)) as isize))) << (((12 as i32)) as u32))))) | ((((*(ring_map).wrapping_offset(((0 as i32)) as isize))) << (((16 as i32)) as u32))))) | ((((*(ring_map).wrapping_offset(((1 as i32)) as isize))) << (((20 as i32)) as u32))))) | ((((*(ring_map).wrapping_offset(((2 as i32)) as isize))) << (((24 as i32)) as u32))))) | ((((*(ring_map).wrapping_offset(((3 as i32)) as isize))) << (((28 as i32)) as u32))));
            (*(remap2)) = (((((((((((((((*(ring_map).wrapping_offset(((0 as i32)) as isize))) | ((((*(ring_map).wrapping_offset(((1 as i32)) as isize))) << (((4 as i32)) as u32))))) | ((((*(ring_map).wrapping_offset(((2 as i32)) as isize))) << (((8 as i32)) as u32))))) | ((((*(ring_map).wrapping_offset(((3 as i32)) as isize))) << (((12 as i32)) as u32))))) | ((((*(ring_map).wrapping_offset(((0 as i32)) as isize))) << (((16 as i32)) as u32))))) | ((((*(ring_map).wrapping_offset(((1 as i32)) as isize))) << (((20 as i32)) as u32))))) | ((((*(ring_map).wrapping_offset(((2 as i32)) as isize))) << (((24 as i32)) as u32))))) | ((((*(ring_map).wrapping_offset(((3 as i32)) as isize))) << (((28 as i32)) as u32))));
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            (*(remap1)) = (((((((((((((((*(ring_map).wrapping_offset(((0 as i32)) as isize))) | ((((*(ring_map).wrapping_offset(((1 as i32)) as isize))) << (((4 as i32)) as u32))))) | ((((*(ring_map).wrapping_offset(((2 as i32)) as isize))) << (((8 as i32)) as u32))))) | ((((*(ring_map).wrapping_offset(((3 as i32)) as isize))) << (((12 as i32)) as u32))))) | ((((*(ring_map).wrapping_offset(((4 as i32)) as isize))) << (((16 as i32)) as u32))))) | ((((*(ring_map).wrapping_offset(((5 as i32)) as isize))) << (((20 as i32)) as u32))))) | ((((*(ring_map).wrapping_offset(((0 as i32)) as isize))) << (((24 as i32)) as u32))))) | ((((*(ring_map).wrapping_offset(((1 as i32)) as isize))) << (((28 as i32)) as u32))));
            (*(remap2)) = (((((((((((((((*(ring_map).wrapping_offset(((2 as i32)) as isize))) | ((((*(ring_map).wrapping_offset(((3 as i32)) as isize))) << (((4 as i32)) as u32))))) | ((((*(ring_map).wrapping_offset(((4 as i32)) as isize))) << (((8 as i32)) as u32))))) | ((((*(ring_map).wrapping_offset(((5 as i32)) as isize))) << (((12 as i32)) as u32))))) | ((((*(ring_map).wrapping_offset(((0 as i32)) as isize))) << (((16 as i32)) as u32))))) | ((((*(ring_map).wrapping_offset(((1 as i32)) as isize))) << (((20 as i32)) as u32))))) | ((((*(ring_map).wrapping_offset(((2 as i32)) as isize))) << (((24 as i32)) as u32))))) | ((((*(ring_map).wrapping_offset(((3 as i32)) as isize))) << (((28 as i32)) as u32))));
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            (*(remap1)) = (((((((((((((((*(ring_map).wrapping_offset(((0 as i32)) as isize))) | ((((*(ring_map).wrapping_offset(((1 as i32)) as isize))) << (((4 as i32)) as u32))))) | ((((*(ring_map).wrapping_offset(((2 as i32)) as isize))) << (((8 as i32)) as u32))))) | ((((*(ring_map).wrapping_offset(((3 as i32)) as isize))) << (((12 as i32)) as u32))))) | ((((*(ring_map).wrapping_offset(((4 as i32)) as isize))) << (((16 as i32)) as u32))))) | ((((*(ring_map).wrapping_offset(((5 as i32)) as isize))) << (((20 as i32)) as u32))))) | ((((*(ring_map).wrapping_offset(((6 as i32)) as isize))) << (((24 as i32)) as u32))))) | ((((*(ring_map).wrapping_offset(((7 as i32)) as isize))) << (((28 as i32)) as u32))));
            (*(remap2)) = (((((((((((((((*(ring_map).wrapping_offset(((0 as i32)) as isize))) | ((((*(ring_map).wrapping_offset(((1 as i32)) as isize))) << (((4 as i32)) as u32))))) | ((((*(ring_map).wrapping_offset(((2 as i32)) as isize))) << (((8 as i32)) as u32))))) | ((((*(ring_map).wrapping_offset(((3 as i32)) as isize))) << (((12 as i32)) as u32))))) | ((((*(ring_map).wrapping_offset(((4 as i32)) as isize))) << (((16 as i32)) as u32))))) | ((((*(ring_map).wrapping_offset(((5 as i32)) as isize))) << (((20 as i32)) as u32))))) | ((((*(ring_map).wrapping_offset(((6 as i32)) as isize))) << (((24 as i32)) as u32))))) | ((((*(ring_map).wrapping_offset(((7 as i32)) as isize))) << (((28 as i32)) as u32))));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            (*(remap1)) = (((((((((((((((*(ring_map).wrapping_offset(((0 as i32)) as isize))) | ((((*(ring_map).wrapping_offset(((1 as i32)) as isize))) << (((4 as i32)) as u32))))) | ((((*(ring_map).wrapping_offset(((2 as i32)) as isize))) << (((8 as i32)) as u32))))) | ((((*(ring_map).wrapping_offset(((0 as i32)) as isize))) << (((12 as i32)) as u32))))) | ((((*(ring_map).wrapping_offset(((1 as i32)) as isize))) << (((16 as i32)) as u32))))) | ((((*(ring_map).wrapping_offset(((2 as i32)) as isize))) << (((20 as i32)) as u32))))) | ((((*(ring_map).wrapping_offset(((0 as i32)) as isize))) << (((24 as i32)) as u32))))) | ((((*(ring_map).wrapping_offset(((1 as i32)) as isize))) << (((28 as i32)) as u32))));
            (*(remap2)) = (((((((((((((((*(ring_map).wrapping_offset(((2 as i32)) as isize))) | ((((*(ring_map).wrapping_offset(((0 as i32)) as isize))) << (((4 as i32)) as u32))))) | ((((*(ring_map).wrapping_offset(((1 as i32)) as isize))) << (((8 as i32)) as u32))))) | ((((*(ring_map).wrapping_offset(((2 as i32)) as isize))) << (((12 as i32)) as u32))))) | ((((*(ring_map).wrapping_offset(((0 as i32)) as isize))) << (((16 as i32)) as u32))))) | ((((*(ring_map).wrapping_offset(((1 as i32)) as isize))) << (((20 as i32)) as u32))))) | ((((*(ring_map).wrapping_offset(((2 as i32)) as isize))) << (((24 as i32)) as u32))))) | ((((*(ring_map).wrapping_offset(((0 as i32)) as isize))) << (((28 as i32)) as u32))));
            break '__kf_sw_1;
        },
    }
}

// source line 2093
unsafe extern "C" fn hal_tx_get_num_tcl_banks_7750() -> u8 {
    return (((8 as i32)) as u8);
}

// source line 2106
unsafe extern "C" fn hal_rx_reo_prev_pn_get_7750(mut ring_desc: *mut core::ffi::c_void, mut prev_pn: *mut u64) {
    let mut reo_desc: *mut reo_destination_ring_with_pn = ((ring_desc) as *mut reo_destination_ring_with_pn);
    (*(prev_pn)) = ((reo_destination_ring_with_pn::__bf_get_prev_pn_23_0(((reo_desc) as *const reo_destination_ring_with_pn))) as u64);
    { let __lp = (prev_pn) as *mut u64; let __old = *__lp; let __nv = (__old | (((((reo_destination_ring_with_pn::__bf_get_prev_pn_55_24(((reo_desc) as *const reo_destination_ring_with_pn))) as u64)) << (((24 as i32)) as u32)))); *__lp = __nv; __nv };
}

// source line 2124
#[inline(always)]
unsafe extern "C" fn hal_cmem_write_7750(mut hal_soc_hdl: *mut hal_soc_handle, mut offset: u32, mut value: u32) {
    let mut hal: *mut hal_soc = ((hal_soc_hdl) as *mut hal_soc);
    hal_write32_mb(hal, offset, value);
}

// source line 2139
unsafe extern "C" fn hal_get_idle_link_bm_id_7750(mut chip_id: u8) -> u8 {
    return (((1 as i32)) as u8);
}

// source line 2156
#[inline(always)]
unsafe extern "C" fn hal_get_first_wow_wakeup_packet_7750(mut buf: *mut u8) -> u8 {
    let mut pkt_tlvs: *mut rx_pkt_tlvs = ((buf) as *mut rx_pkt_tlvs);
    return ((rx_msdu_end_compact::__bf_get_reserved_1a((((&raw mut ((*(pkt_tlvs)).msdu_end_tlv).rx_msdu_end)) as *const rx_msdu_end_compact))) as u8);
}

// source line 2164
unsafe extern "C" fn hal_get_rx_max_ba_window_7750(mut tid: i32) -> u16 {
    return (((1024 as i32)) as u16);
}

// source line 2177
unsafe extern "C" fn hal_get_reo_qdesc_size_7750(mut ba_window_size: u32, mut tid: i32) -> u32 {
    if ((tid) != ((16 as i32))) {
        ba_window_size = ((hal_get_rx_max_ba_window_7750(tid)) as u32);
    }
    if ((ba_window_size) <= ((((1 as i32)) as u32))) {
        if ((tid) != ((16 as i32))) {
            return (((256 as u64)) as u32);
        } else {
            return (((128u64)) as u32);
        }
    }
    if ((ba_window_size) <= ((((105 as i32)) as u32))) {
        return (((256 as u64)) as u32);
    }
    if ((ba_window_size) <= ((((210 as i32)) as u32))) {
        return (((384 as u64)) as u32);
    }
    if ((ba_window_size) <= ((((256 as i32)) as u32))) {
        return (((512 as u64)) as u32);
    }
    return (((1536 as u64)) as u32);
}

// source line 2300
#[inline(always)]
unsafe extern "C" fn hal_get_tsf_time_7750(mut hal_soc_hdl: *mut hal_soc_handle, mut tsf_id: u32, mut mac_id: u32, mut tsf: *mut u64, mut tsf_sync_soc_time: *mut u64) {
}

// source line 2307
unsafe extern "C" fn hal_rx_reo_ent_get_src_link_id_7750(mut rx_desc: *mut hal_rxdma_desc, mut src_link_id: *mut u8) -> u32 {
    let mut reo_ent_desc: *mut reo_entrance_ring = ((rx_desc) as *mut reo_entrance_ring);
    (*(src_link_id)) = ((reo_entrance_ring::__bf_get_src_link_id(((reo_ent_desc) as *const reo_entrance_ring))) as u8);
    return (0 as u32);
}

// source line 2324
#[inline(always)]
unsafe extern "C" fn hal_rx_en_mcast_fp_data_filter_7750() -> bool {
    return ((0 as i32)) != 0;
}

// source line 2337
#[inline(always)]
unsafe extern "C" fn hal_srng_dst_hw_init_misc_1_7750(mut srng: *mut hal_srng) {
    let mut reg_val: u32 = (0 as u32);
    if ((*(srng)).pointer_num_threshold) != 0 {
        { let __old = reg_val; let __nv = (__old | ((((((((*(srng)).pointer_num_threshold) as i32)) & ((63 as i32)))) as u32))); reg_val = __nv; __nv };
    }
    if ((*(srng)).pointer_timer_threshold) != 0 {
        { let __old = reg_val; let __nv = (__old | ((((((((((*(srng)).pointer_timer_threshold) as i32)) << (((16 as i32)) as u32))) as u32)) & ((4294901760 as u32))))); reg_val = __nv; __nv };
    }
    if (reg_val) != 0 {
        hal_write_address_32_mb((*(srng)).hal_soc, ((((*((((&raw mut (*(srng)).hwreg_base)) as *mut *mut core::ffi::c_void)).wrapping_offset(((0 as i32)) as isize))) as *mut u8).wrapping_offset(((*((((&raw mut (*((*(srng)).hal_soc)).hal_hw_reg_offset)) as *mut i32)).wrapping_offset(((9 as i32)) as isize))) as isize) as *mut core::ffi::c_void), reg_val, ((0 as i32)) != 0);
    }
}

// source line 2364
#[inline(always)]
unsafe extern "C" fn hal_srng_hw_reg_offset_init_misc_1_7750(mut hal_soc: *mut hal_soc) {
    let mut hw_reg_offset: *mut i32 = (((&raw mut (*(hal_soc)).hal_hw_reg_offset)) as *mut i32);
    (*(hw_reg_offset).wrapping_offset(((9 as i32)) as isize)) = (116 as i32);
}

// source line 2382
#[inline(always)]
unsafe extern "C" fn hal_srng_dst_hw_init_7750(mut hal_soc: *mut hal_soc, mut srng: *mut hal_srng, mut idle_check: bool, mut idx: u32) {
    hal_srng_dst_hw_init_misc_1_7750(srng);
    hal_srng_dst_hw_init_generic(hal_soc, srng, idle_check, idx);
}

// source line 2393
unsafe extern "C" fn hal_rx_flow_cmem_update_reo_dst_ind_wcn7750(mut hal_soc: *mut hal_soc, mut cmem_ba: u32, mut flow_idx: u32, mut reo_dest_ind: u8) {
    let mut fse_offset: u32 = 0 as u32;
    let mut value: u32 = 0 as u32;
    fse_offset = ((cmem_ba).wrapping_add(((flow_idx).wrapping_mul((((64 as i32)) as u32)))));
    value = hal_read32_mb_cmem(hal_soc, ((fse_offset).wrapping_add((((36 as i32)) as u32))));
    { let __old = value; let __nv = (__old & ((((!((520093696 as i32)))) as u32))); value = __nv; __nv };
    { let __old = value; let __nv = (__old | (((((((((reo_dest_ind) as i32)) << (((24 as i32)) as u32))) & ((520093696 as i32)))) as u32))); value = __nv; __nv };
    hal_write32_mb_cmem(hal_soc, ((fse_offset).wrapping_add((((36 as i32)) as u32))), value);
}

// source line 2420
#[inline(always)]
unsafe extern "C" fn hal_hw_attach_passthru_ops(mut hal_soc: *mut hal_soc) {
}

// source line 2425
unsafe extern "C" fn hal_hw_txrx_ops_attach_7750(mut hal_soc: *mut hal_soc) {
    (*((*(hal_soc)).ops)).hal_srng_dst_hw_init = Some(hal_srng_dst_hw_init_7750);
    (*((*(hal_soc)).ops)).hal_srng_src_hw_init = Some(hal_srng_src_hw_init_generic);
    (*((*(hal_soc)).ops)).hal_get_hw_hptp = Some(hal_get_hw_hptp_generic);
    (*((*(hal_soc)).ops)).hal_get_window_address = Some(hal_get_window_address_7750);
    (*((*(hal_soc)).ops)).hal_reo_set_err_dst_remap = Some(hal_reo_set_err_dst_remap_7750);
    (*((*(hal_soc)).ops)).hal_reo_enable_pn_in_dest = Some(hal_reo_enable_pn_in_dest_7750);
    (*((*(hal_soc)).ops)).hal_get_rx_max_ba_window = Some(hal_get_rx_max_ba_window_7750);
    (*((*(hal_soc)).ops)).hal_get_reo_qdesc_size = Some(hal_get_reo_qdesc_size_7750);
    (*((*(hal_soc)).ops)).hal_tx_set_dscp_tid_map = Some(hal_tx_set_dscp_tid_map_7750);
    (*((*(hal_soc)).ops)).hal_tx_update_dscp_tid = Some(hal_tx_update_dscp_tid_7750);
    (*((*(hal_soc)).ops)).hal_tx_comp_get_status = Some(hal_tx_comp_get_status_generic_be);
    (*((*(hal_soc)).ops)).hal_tx_init_cmd_credit_ring = Some(hal_tx_init_cmd_credit_ring_7750);
    (*((*(hal_soc)).ops)).hal_tx_config_rbm_mapping_be = Some(hal_tx_config_rbm_mapping_be_7750);
    (*((*(hal_soc)).ops)).hal_rx_msdu_start_nss_get = Some(hal_rx_tlv_nss_get_be);
    (*((*(hal_soc)).ops)).hal_rx_mon_hw_desc_get_mpdu_status = Some(hal_rx_mon_hw_desc_get_mpdu_status_be);
    (*((*(hal_soc)).ops)).hal_rx_get_tlv = Some(hal_rx_get_tlv_7750);
    (*((*(hal_soc)).ops)).hal_rx_pkt_hdr_get = Some(hal_rx_pkt_hdr_get_be);
    (*((*(hal_soc)).ops)).hal_rx_proc_phyrx_other_receive_info_tlv = Some(hal_rx_proc_phyrx_other_receive_info_tlv_7750);
    (*((*(hal_soc)).ops)).hal_rx_dump_msdu_end_tlv = Some(hal_rx_dump_msdu_end_tlv_7750);
    (*((*(hal_soc)).ops)).hal_rx_dump_mpdu_start_tlv = Some(hal_rx_dump_mpdu_start_tlv_7750);
    (*((*(hal_soc)).ops)).hal_rx_dump_pkt_tlvs = Some(hal_rx_dump_pkt_tlvs_7750);
    (*((*(hal_soc)).ops)).hal_rx_desc_get_80211_hdr = Some(hal_rx_desc_get_80211_hdr_be);
    (*((*(hal_soc)).ops)).hal_get_link_desc_size = Some(hal_get_link_desc_size_7750);
    (*((*(hal_soc)).ops)).hal_rx_mpdu_start_tid_get = Some(hal_rx_tlv_tid_get_be);
    (*((*(hal_soc)).ops)).hal_rx_msdu_start_reception_type_get = Some(hal_rx_tlv_reception_type_get_be);
    (*((*(hal_soc)).ops)).hal_rx_msdu_end_da_idx_get = Some(hal_rx_msdu_end_da_idx_get_be);
    (*((*(hal_soc)).ops)).hal_rx_msdu_desc_info_get_ptr = Some(hal_rx_msdu_desc_info_get_ptr_7750);
    (*((*(hal_soc)).ops)).hal_rx_link_desc_msdu0_ptr = Some(hal_rx_link_desc_msdu0_ptr_7750);
    (*((*(hal_soc)).ops)).hal_reo_status_get_header = Some(hal_reo_status_get_header_7750);
    (*((*(hal_soc)).ops)).hal_rx_status_get_tlv_info = Some(hal_rx_status_get_tlv_info_wrapper_be);
    (*((*(hal_soc)).ops)).hal_rx_wbm_err_info_get = Some(hal_rx_wbm_err_info_get_generic_be);
    (*((*(hal_soc)).ops)).hal_rx_priv_info_set_in_tlv = Some(hal_rx_priv_info_set_in_tlv_7750);
    (*((*(hal_soc)).ops)).hal_rx_priv_info_get_from_tlv = Some(hal_rx_priv_info_get_from_tlv_7750);
    (*((*(hal_soc)).ops)).hal_rx_mpdu_start_wmask_get = Some(hal_rx_mpdu_start_wmask_get_be);
    (*((*(hal_soc)).ops)).hal_rx_msdu_end_wmask_get = Some(hal_rx_msdu_end_wmask_get_be);
    (*((*(hal_soc)).ops)).hal_rx_mpdu_start_tlv_tag_valid = Some(hal_rx_mpdu_start_tlv_tag_valid_7750);
    (*((*(hal_soc)).ops)).hal_tx_set_pcp_tid_map = Some(hal_tx_set_pcp_tid_map_generic_be);
    (*((*(hal_soc)).ops)).hal_tx_update_pcp_tid_map = Some(hal_tx_update_pcp_tid_generic_be);
    (*((*(hal_soc)).ops)).hal_tx_set_tidmap_prty = Some(hal_tx_update_tidmap_prty_generic_be);
    (*((*(hal_soc)).ops)).hal_rx_get_rx_fragment_number = Some(hal_rx_get_rx_fragment_number_be);
    (*((*(hal_soc)).ops)).hal_rx_msdu_end_da_is_mcbc_get = Some(hal_rx_tlv_da_is_mcbc_get_be);
    (*((*(hal_soc)).ops)).hal_rx_msdu_end_sa_is_valid_get = Some(hal_rx_tlv_sa_is_valid_get_be);
    { { let __lp = ((&raw mut (*((*(hal_soc)).ops)).hal_rx_msdu_end_sa_idx_get)) as *mut Option<unsafe extern "C" fn(*mut u8) -> u16>; let __v: Option<unsafe extern "C" fn(*mut u8) -> u16> = Some(hal_rx_tlv_sa_idx_get_be); *__lp = __v; __v }; { let __lp = ((&raw mut (*((*(hal_soc)).ops)).hal_rx_desc_is_first_msdu)) as *mut Option<unsafe extern "C" fn(*mut core::ffi::c_void) -> u32>; let __v: Option<unsafe extern "C" fn(*mut core::ffi::c_void) -> u32> = Some(hal_rx_desc_is_first_msdu_be); *__lp = __v; __v } };
    (*((*(hal_soc)).ops)).hal_rx_msdu_end_l3_hdr_padding_get = Some(hal_rx_tlv_l3_hdr_padding_get_be);
    (*((*(hal_soc)).ops)).hal_rx_msdu_end_l3_hdr_padding_set = Some(hal_rx_tlv_l3_hdr_padding_set_be);
    (*((*(hal_soc)).ops)).hal_rx_encryption_info_valid = Some(hal_rx_encryption_info_valid_be);
    (*((*(hal_soc)).ops)).hal_rx_print_pn = Some(hal_rx_print_pn_be);
    (*((*(hal_soc)).ops)).hal_rx_msdu_end_first_msdu_get = Some(hal_rx_tlv_first_msdu_get_be);
    (*((*(hal_soc)).ops)).hal_rx_msdu_end_da_is_valid_get = Some(hal_rx_tlv_da_is_valid_get_be);
    (*((*(hal_soc)).ops)).hal_rx_msdu_end_last_msdu_get = Some(hal_rx_tlv_last_msdu_get_be);
    (*((*(hal_soc)).ops)).hal_rx_get_mpdu_mac_ad4_valid = Some(hal_rx_get_mpdu_mac_ad4_valid_be);
    (*((*(hal_soc)).ops)).hal_rx_mpdu_start_sw_peer_id_get = Some(hal_rx_mpdu_start_sw_peer_id_get_7750);
    (*((*(hal_soc)).ops)).hal_rx_tlv_peer_meta_data_get = Some(hal_rx_peer_meta_data_get_7750);
    (*((*(hal_soc)).ops)).hal_rx_mpdu_get_to_ds = Some(hal_rx_mpdu_get_to_ds_be);
    (*((*(hal_soc)).ops)).hal_rx_mpdu_get_fr_ds = Some(hal_rx_mpdu_get_fr_ds_be);
    (*((*(hal_soc)).ops)).hal_rx_get_mpdu_frame_control_valid = Some(hal_rx_get_mpdu_frame_control_valid_be);
    (*((*(hal_soc)).ops)).hal_rx_mpdu_get_addr1 = Some(hal_rx_mpdu_get_addr1_be);
    (*((*(hal_soc)).ops)).hal_rx_mpdu_get_addr2 = Some(hal_rx_mpdu_get_addr2_be);
    (*((*(hal_soc)).ops)).hal_rx_mpdu_get_addr3 = Some(hal_rx_mpdu_get_addr3_be);
    (*((*(hal_soc)).ops)).hal_rx_get_mpdu_sequence_control_valid = Some(hal_rx_get_mpdu_sequence_control_valid_be);
    (*((*(hal_soc)).ops)).hal_rx_is_unicast = Some(hal_rx_is_unicast_be);
    (*((*(hal_soc)).ops)).hal_rx_tid_get = Some(hal_rx_tid_get_be);
    (*((*(hal_soc)).ops)).hal_rx_hw_desc_get_ppduid_get = Some(hal_rx_hw_desc_get_ppduid_get_7750);
    (*((*(hal_soc)).ops)).hal_rx_msdu0_buffer_addr_lsb = Some(hal_rx_msdu0_buffer_addr_lsb_7750);
    (*((*(hal_soc)).ops)).hal_rx_msdu_desc_info_ptr_get = Some(hal_rx_msdu_desc_info_ptr_get_7750);
    (*((*(hal_soc)).ops)).hal_ent_mpdu_desc_info = Some(hal_ent_mpdu_desc_info_7750);
    (*((*(hal_soc)).ops)).hal_dst_mpdu_desc_info = Some(hal_dst_mpdu_desc_info_7750);
    (*((*(hal_soc)).ops)).hal_rx_phy_legacy_get_rssi = Some(hal_rx_phy_legacy_get_rssi_7750);
    (*((*(hal_soc)).ops)).hal_rx_get_fc_valid = Some(hal_rx_get_fc_valid_be);
    (*((*(hal_soc)).ops)).hal_rx_get_to_ds_flag = Some(hal_rx_get_to_ds_flag_be);
    (*((*(hal_soc)).ops)).hal_rx_get_mac_addr2_valid = Some(hal_rx_get_mac_addr2_valid_be);
    (*((*(hal_soc)).ops)).hal_rx_get_ppdu_id = Some(hal_rx_get_ppdu_id_be);
    (*((*(hal_soc)).ops)).hal_reo_config = Some(hal_reo_config_7750);
    (*((*(hal_soc)).ops)).hal_rx_msdu_flow_idx_get = Some(hal_rx_msdu_flow_idx_get_be);
    (*((*(hal_soc)).ops)).hal_rx_msdu_flow_idx_invalid = Some(hal_rx_msdu_flow_idx_invalid_be);
    (*((*(hal_soc)).ops)).hal_rx_msdu_flow_idx_timeout = Some(hal_rx_msdu_flow_idx_timeout_be);
    (*((*(hal_soc)).ops)).hal_rx_msdu_fse_metadata_get = Some(hal_rx_msdu_fse_metadata_get_be);
    (*((*(hal_soc)).ops)).hal_rx_msdu_cce_match_get = Some(hal_rx_msdu_cce_match_get_be);
    (*((*(hal_soc)).ops)).hal_rx_msdu_cce_metadata_get = Some(hal_rx_msdu_cce_metadata_get_be);
    (*((*(hal_soc)).ops)).hal_rx_msdu_get_flow_params = Some(hal_rx_msdu_get_flow_params_be);
    (*((*(hal_soc)).ops)).hal_rx_tlv_get_tcp_chksum = Some(hal_rx_tlv_get_tcp_chksum_be);
    (*((*(hal_soc)).ops)).hal_rx_get_rx_sequence = Some(hal_rx_get_rx_sequence_be);
    (*((*(hal_soc)).ops)).hal_rx_get_bb_info = Some(hal_rx_get_bb_info_7750);
    (*((*(hal_soc)).ops)).hal_rx_get_rtt_info = Some(hal_rx_get_rtt_info_7750);
    (*((*(hal_soc)).ops)).hal_rx_msdu_packet_metadata_get = Some(hal_rx_msdu_packet_metadata_get_generic_be);
    (*((*(hal_soc)).ops)).hal_rx_get_fisa_cumulative_l4_checksum = Some(hal_rx_get_fisa_cumulative_l4_checksum_be);
    (*((*(hal_soc)).ops)).hal_rx_get_fisa_cumulative_ip_length = Some(hal_rx_get_fisa_cumulative_ip_length_be);
    (*((*(hal_soc)).ops)).hal_rx_get_udp_proto = Some(hal_rx_get_udp_proto_be);
    (*((*(hal_soc)).ops)).hal_rx_get_fisa_flow_agg_continuation = Some(hal_rx_get_flow_agg_continuation_be);
    (*((*(hal_soc)).ops)).hal_rx_get_fisa_flow_agg_count = Some(hal_rx_get_flow_agg_count_be);
    (*((*(hal_soc)).ops)).hal_rx_get_fisa_timeout = Some(hal_rx_get_fisa_timeout_be);
    (*((*(hal_soc)).ops)).hal_rx_reo_prev_pn_get = Some(hal_rx_reo_prev_pn_get_7750);
    hal_register_rx_pkt_hdr_tlv_api_7750(hal_soc);
    (*((*(hal_soc)).ops)).hal_rx_msdu_end_offset_get = Some(hal_rx_msdu_end_offset_get_generic);
    (*((*(hal_soc)).ops)).hal_rx_mpdu_start_offset_get = Some(hal_rx_mpdu_start_offset_get_generic);
    (*((*(hal_soc)).ops)).hal_rx_flow_setup_fse = Some(hal_rx_flow_setup_fse_7750);
    (*((*(hal_soc)).ops)).hal_rx_flow_get_tuple_info = Some(hal_rx_flow_get_tuple_info_be);
    (*((*(hal_soc)).ops)).hal_rx_flow_delete_entry = Some(hal_rx_flow_delete_entry_be);
    (*((*(hal_soc)).ops)).hal_rx_fst_get_fse_size = Some(hal_rx_fst_get_fse_size_be);
    (*((*(hal_soc)).ops)).hal_compute_reo_remap_ix2_ix3 = Some(hal_compute_reo_remap_ix2_ix3_7750);
    (*((*(hal_soc)).ops)).hal_rx_flow_setup_cmem_fse = Some(hal_rx_flow_setup_cmem_fse_7750);
    (*((*(hal_soc)).ops)).hal_rx_flow_get_cmem_fse_ts = Some(hal_rx_flow_get_cmem_fse_ts_7750);
    (*((*(hal_soc)).ops)).hal_rx_flow_get_cmem_fse = Some(hal_rx_flow_get_cmem_fse_7750);
    (*((*(hal_soc)).ops)).hal_cmem_write = Some(hal_cmem_write_7750);
    (*((*(hal_soc)).ops)).hal_rx_msdu_get_reo_destination_indication = Some(hal_rx_msdu_get_reo_destination_indication_be);
    (*((*(hal_soc)).ops)).hal_tx_get_num_tcl_banks = Some(hal_tx_get_num_tcl_banks_7750);
    (*((*(hal_soc)).ops)).hal_rx_get_tlv_size = Some(hal_rx_get_tlv_size_generic_be);
    (*((*(hal_soc)).ops)).hal_rx_msdu_is_wlan_mcast = Some(hal_rx_msdu_is_wlan_mcast_generic_be);
    (*((*(hal_soc)).ops)).hal_rx_tlv_bw_get = Some(hal_rx_tlv_bw_get_be);
    (*((*(hal_soc)).ops)).hal_rx_tlv_get_is_decrypted = Some(hal_rx_tlv_get_is_decrypted_be);
    (*((*(hal_soc)).ops)).hal_rx_tlv_mic_err_get = Some(hal_rx_tlv_mic_err_get_be);
    (*((*(hal_soc)).ops)).hal_rx_tlv_get_pkt_type = Some(hal_rx_tlv_get_pkt_type_be);
    (*((*(hal_soc)).ops)).hal_rx_tlv_get_freq = Some(hal_rx_tlv_get_freq_7750);
    (*((*(hal_soc)).ops)).hal_rx_tlv_mpdu_len_err_get = Some(hal_rx_tlv_mpdu_len_err_get_be);
    (*((*(hal_soc)).ops)).hal_rx_tlv_mpdu_fcs_err_get = Some(hal_rx_tlv_mpdu_fcs_err_get_be);
    (*((*(hal_soc)).ops)).hal_rx_tlv_first_mpdu_get = Some(hal_rx_tlv_first_mpdu_get_be);
    (*((*(hal_soc)).ops)).hal_rx_tlv_decrypt_err_get = Some(hal_rx_tlv_decrypt_err_get_be);
    (*((*(hal_soc)).ops)).hal_rx_tlv_rate_mcs_get = Some(hal_rx_tlv_rate_mcs_get_be);
    (*((*(hal_soc)).ops)).hal_rx_tlv_sgi_get = Some(hal_rx_tlv_sgi_get_be);
    (*((*(hal_soc)).ops)).hal_rx_tlv_decap_format_get = Some(hal_rx_tlv_decap_format_get_be);
    (*((*(hal_soc)).ops)).hal_rx_tlv_get_offload_info = Some(hal_rx_tlv_get_offload_info_be);
    (*((*(hal_soc)).ops)).hal_rx_tlv_msdu_done_get = Some(hal_rx_tlv_msdu_done_get_be);
    (*((*(hal_soc)).ops)).hal_rx_tlv_msdu_len_get = Some(hal_rx_msdu_start_msdu_len_get_be);
    (*((*(hal_soc)).ops)).hal_rx_get_frame_ctrl_field = Some(hal_rx_get_frame_ctrl_field_be);
    (*((*(hal_soc)).ops)).hal_rx_get_proto_params = Some(hal_rx_get_proto_params_be);
    (*((*(hal_soc)).ops)).hal_rx_get_l3_l4_offsets = Some(hal_rx_get_l3_l4_offsets_be);
    (*((*(hal_soc)).ops)).hal_rx_tlv_csum_err_get = Some(hal_rx_tlv_csum_err_get_be);
    (*((*(hal_soc)).ops)).hal_rx_mpdu_info_ampdu_flag_get = Some(hal_rx_mpdu_info_ampdu_flag_get_7750);
    (*((*(hal_soc)).ops)).hal_rx_tlv_msdu_len_set = Some(hal_rx_msdu_start_msdu_len_set_be);
    (*((*(hal_soc)).ops)).hal_rx_tlv_populate_mpdu_desc_info = Some(hal_rx_tlv_populate_mpdu_desc_info_7750);
    (*((*(hal_soc)).ops)).hal_get_idle_link_bm_id = Some(hal_get_idle_link_bm_id_7750);
    (*((*(hal_soc)).ops)).hal_get_first_wow_wakeup_packet = Some(hal_get_first_wow_wakeup_packet_7750);
    (*((*(hal_soc)).ops)).hal_compute_reo_remap_ix0 = (Option::<unsafe extern "C" fn(*mut u32)>::None);
    (*((*(hal_soc)).ops)).hal_rx_tlv_l3_type_get = Some(hal_rx_tlv_l3_type_get_7750);
    (*((*(hal_soc)).ops)).hal_tx_vdev_mismatch_routing_set = Some(hal_tx_vdev_mismatch_routing_set_generic_be);
    (*((*(hal_soc)).ops)).hal_tx_mcast_mlo_reinject_routing_set = Some(hal_tx_mcast_mlo_reinject_routing_set_generic_be);
    (*((*(hal_soc)).ops)).hal_get_ba_aging_timeout = Some(hal_get_ba_aging_timeout_be_generic);
    (*((*(hal_soc)).ops)).hal_setup_link_idle_list = Some(hal_setup_link_idle_list_generic_be);
    (*((*(hal_soc)).ops)).hal_cookie_conversion_reg_cfg_be = Some(hal_cookie_conversion_reg_cfg_generic_be);
    (*((*(hal_soc)).ops)).hal_set_ba_aging_timeout = Some(hal_set_ba_aging_timeout_be_generic);
    (*((*(hal_soc)).ops)).hal_tx_populate_bank_register = Some(hal_tx_populate_bank_register_be);
    (*((*(hal_soc)).ops)).hal_tx_vdev_mcast_ctrl_set = Some(hal_tx_vdev_mcast_ctrl_set_be);
    (*((*(hal_soc)).ops)).hal_get_tsf_time = Some(hal_get_tsf_time_7750);
    (*((*(hal_soc)).ops)).hal_rx_reo_ent_get_src_link_id = Some(hal_rx_reo_ent_get_src_link_id_7750);
    (*((*(hal_soc)).ops)).hal_srng_set_msi_config = Some(hal_srng_set_msi_config);
    (*((*(hal_soc)).ops)).hal_rx_en_mcast_fp_data_filter = Some(hal_rx_en_mcast_fp_data_filter_7750);
    (*((*(hal_soc)).ops)).hal_rx_flow_cmem_update_reo_dst_ind = Some(hal_rx_flow_cmem_update_reo_dst_ind_wcn7750);
    hal_hw_attach_passthru_ops(hal_soc);
}

// source line 3151
#[inline(always)]
unsafe extern "C" fn hal_srng_hw_reg_offset_init_7750(mut hal_soc: *mut hal_soc) {
    let mut hw_reg_offset: *mut i32 = (((&raw mut (*(hal_soc)).hal_hw_reg_offset)) as *mut i32);
    { { { { let __lp = (((hw_reg_offset).wrapping_offset(((10 as i32)) as isize))) as *mut i32; let __v: i32 = (88 as i32); *__lp = __v; __v }; { let __lp = (((hw_reg_offset).wrapping_offset(((11 as i32)) as isize))) as *mut i32; let __v: i32 = (92 as i32); *__lp = __v; __v } }; { let __lp = (((hw_reg_offset).wrapping_offset(((12 as i32)) as isize))) as *mut i32; let __v: i32 = (96 as i32); *__lp = __v; __v } }; { let __lp = (((hw_reg_offset).wrapping_offset(((16 as i32)) as isize))) as *mut i32; let __v: i32 = (84 as i32); *__lp = __v; __v } };
    hal_srng_hw_reg_offset_init_misc_1_7750(hal_soc);
}

// source line 3163
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hal_wcn7750_attach(mut hal_soc: *mut hal_soc) {
    (*(hal_soc)).hw_srng_table = (((&raw mut (hw_srng_table_7750))) as *mut hal_hw_srng_config);
    hal_srng_hw_reg_offset_init_generic(hal_soc);
    hal_srng_hw_reg_offset_init_7750(hal_soc);
    hal_hw_txrx_default_ops_attach_be(hal_soc);
    hal_hw_txrx_ops_attach_7750(hal_soc);
}

