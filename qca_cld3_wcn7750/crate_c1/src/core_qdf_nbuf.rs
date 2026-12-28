// ===========================================================================
// LAYER 1: Module Core Logic — qdf_nbuf
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/qdf/linux/src/qdf_nbuf.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_t79_dma_map_single_attrs"]
    fn dma_map_single_attrs(dev: *mut device, ptr: *mut core::ffi::c_void, size: u64, dir: u32, attrs: u64) -> u64;
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static mut alloc_track_timer: qdf_track_timer = unsafe { core::mem::zeroed() };
    pub static mut nbuf_tx_mgmt: [u32; 12] = [0 as u32; 12];
    pub static mut nbuf_tx_data: [u32; 12] = [0 as u32; 12];
    #[unsafe(no_mangle)]
    pub static mut qdf_trace_update_cb: Option<unsafe extern "C" fn(*mut u8)> = None;
    #[unsafe(no_mangle)]
    pub static mut nbuf_free_cb: Option<unsafe extern "C" fn(*mut sk_buff)> = None;
    #[unsafe(no_mangle)]
    pub static mut ATH_OUI: [u8; 3] = unsafe { { let mut __init: [u8; 3] = core::mem::zeroed();
__init[0] = (0 as u8);
__init[1] = (((3 as i32)) as u8);
__init[2] = (((127 as i32)) as u8);
__init } };
}
use __globals::alloc_track_timer;
use __globals::nbuf_tx_mgmt;
use __globals::nbuf_tx_data;
pub use __globals::qdf_trace_update_cb;
pub use __globals::nbuf_free_cb;
pub use __globals::ATH_OUI;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_nbuf_get_ether_type: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_nbuf_get_ether_type ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_nbuf_get_dot11_type: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_nbuf_get_dot11_type ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_nbuf_tx_desc_count_display: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_nbuf_tx_desc_count_display ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_nbuf_tx_desc_count_clear: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_nbuf_tx_desc_count_clear ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_nbuf_set_state: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_nbuf_set_state ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_nbuf_alloc: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_nbuf_alloc ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_nbuf_frag_alloc: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_nbuf_frag_alloc ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_nbuf_alloc_no_recycler: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_nbuf_alloc_no_recycler ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_nbuf_free: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_nbuf_free ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_nbuf_clone: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_nbuf_clone ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_nbuf_page_frag_alloc: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_nbuf_page_frag_alloc ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_nbuf_page_pool_alloc: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_nbuf_page_pool_alloc ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_nbuf_dev_kfree_list: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_nbuf_dev_kfree_list ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_nbuf_map: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_nbuf_map ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_nbuf_unmap: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_nbuf_unmap ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_nbuf_map_single: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_nbuf_map_single ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_nbuf_unmap_single: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_nbuf_unmap_single ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_nbuf_set_rx_cksum: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_nbuf_set_rx_cksum ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_nbuf_get_tx_cksum: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_nbuf_get_tx_cksum ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_nbuf_get_tid: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_nbuf_get_tid ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_nbuf_set_tid: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_nbuf_set_tid ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_nbuf_get_exemption_type: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_nbuf_get_exemption_type ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_nbuf_reg_trace_cb: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_nbuf_reg_trace_cb ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_nbuf_data_get_dhcp_subtype: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_nbuf_data_get_dhcp_subtype ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_nbuf_data_get_eapol_subtype: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_nbuf_data_get_eapol_subtype ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_nbuf_data_get_ipv4_proto: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_nbuf_data_get_ipv4_proto ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_nbuf_data_is_ipv4_pkt: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_nbuf_data_is_ipv4_pkt ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_nbuf_dot11_data_is_ipv4_pkt: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_nbuf_dot11_data_is_ipv4_pkt ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_nbuf_sock_is_valid_fullsock: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_nbuf_sock_is_valid_fullsock ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_nbuf_sock_is_ipv4_pkt: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_nbuf_sock_is_ipv4_pkt ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_nbuf_sock_is_ipv6_pkt: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_nbuf_sock_is_ipv6_pkt ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_nbuf_sock_is_udp_pkt: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_nbuf_sock_is_udp_pkt ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_nbuf_sock_is_tcp_pkt: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_nbuf_sock_is_tcp_pkt ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_nbuf_data_is_ipv4_dhcp_pkt: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_nbuf_data_is_ipv4_dhcp_pkt ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_nbuf_dot11_data_is_ipv4_dhcp_pkt: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_nbuf_dot11_data_is_ipv4_dhcp_pkt ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_nbuf_data_is_ipv4_eapol_pkt: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_nbuf_data_is_ipv4_eapol_pkt ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_nbuf_dot11_data_is_ipv4_eapol_pkt: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_nbuf_dot11_data_is_ipv4_eapol_pkt ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_nbuf_is_ipv4_wapi_pkt: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_nbuf_is_ipv4_wapi_pkt ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_nbuf_data_is_ipv4_igmp_pkt: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_nbuf_data_is_ipv4_igmp_pkt ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_nbuf_data_is_ipv6_igmp_pkt: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_nbuf_data_is_ipv6_igmp_pkt ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_nbuf_is_ipv4_igmp_leave_pkt: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_nbuf_is_ipv4_igmp_leave_pkt ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_nbuf_is_ipv6_igmp_leave_pkt: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_nbuf_is_ipv6_igmp_leave_pkt ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_nbuf_is_ipv4_tdls_pkt: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_nbuf_is_ipv4_tdls_pkt ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_nbuf_data_is_ipv4_arp_pkt: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_nbuf_data_is_ipv4_arp_pkt ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_nbuf_dot11_data_is_ipv4_arp_pkt: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_nbuf_dot11_data_is_ipv4_arp_pkt ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_nbuf_data_is_dns_query: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_nbuf_data_is_dns_query ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_nbuf_dot11_data_is_dns_query: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_nbuf_dot11_data_is_dns_query ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_nbuf_data_is_dns_response: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_nbuf_data_is_dns_response ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_nbuf_dot11_data_is_dns_response: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_nbuf_dot11_data_is_dns_response ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_nbuf_data_is_icmpv4_req: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_nbuf_data_is_icmpv4_req ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_nbuf_data_is_icmpv4_rsp: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_nbuf_data_is_icmpv4_rsp ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_nbuf_data_is_icmpv4_redirect: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_nbuf_data_is_icmpv4_redirect ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_nbuf_data_is_icmpv6_redirect: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_nbuf_data_is_icmpv6_redirect ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_nbuf_data_is_ipv6_pkt: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_nbuf_data_is_ipv6_pkt ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_nbuf_dot11_data_is_ipv6_pkt: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_nbuf_dot11_data_is_ipv6_pkt ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_nbuf_data_is_ipv6_dhcp_pkt: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_nbuf_data_is_ipv6_dhcp_pkt ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_nbuf_dot11_data_is_ipv6_dhcp_pkt: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_nbuf_dot11_data_is_ipv6_dhcp_pkt ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_nbuf_data_is_ipv6_mdns_pkt: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_nbuf_data_is_ipv6_mdns_pkt ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_nbuf_data_is_icmp_pkt: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_nbuf_data_is_icmp_pkt ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_nbuf_dot11_data_is_icmp_pkt: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_nbuf_dot11_data_is_icmp_pkt ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_nbuf_data_is_icmpv6_pkt: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_nbuf_data_is_icmpv6_pkt ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_nbuf_dot11_data_is_icmpv6_pkt: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_nbuf_dot11_data_is_icmpv6_pkt ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_nbuf_is_bcast_pkt: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_nbuf_is_bcast_pkt ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_nbuf_fast_xmit: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_nbuf_fast_xmit ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_nbuf_set_fast_xmit: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_nbuf_set_fast_xmit ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_record_nbuf_nbytes: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_record_nbuf_nbytes ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_nbuf_get_tso_info: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_nbuf_get_tso_info ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_nbuf_unmap_tso_segment: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_nbuf_unmap_tso_segment ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_nbuf_get_tcp_payload_len: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_nbuf_get_tcp_payload_len ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_nbuf_get_tso_num_seg: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_nbuf_get_tso_num_seg ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_dmaaddr_to_32s: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_dmaaddr_to_32s ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_nbuf_inc_users: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_nbuf_inc_users ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_nbuf_get_users: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_nbuf_get_users ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_nbuf_ref: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_nbuf_ref ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_nbuf_shared: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_nbuf_shared ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_nbuf_dmamap_create: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_nbuf_dmamap_create ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_nbuf_dmamap_destroy: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_nbuf_dmamap_destroy ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_nbuf_map_nbytes: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_nbuf_map_nbytes ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_nbuf_unmap_nbytes: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_nbuf_unmap_nbytes ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_nbuf_dma_map_info: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_nbuf_dma_map_info ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_nbuf_frag_info: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_nbuf_frag_info ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_nbuf_get_frag_size: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_nbuf_get_frag_size ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_nbuf_frag_map: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_nbuf_frag_map ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_nbuf_dmamap_set_cb: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_nbuf_dmamap_set_cb ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_nbuf_sync_for_cpu: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_nbuf_sync_for_cpu ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_nbuf_update_radiotap: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_nbuf_update_radiotap ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_nbuf_reg_free_cb: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_nbuf_reg_free_cb ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_nbuf_classify_pkt: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_nbuf_classify_pkt ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_nbuf_init: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_nbuf_init ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_nbuf_move_frag_page_offset: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_nbuf_move_frag_page_offset ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_nbuf_remove_frag: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_nbuf_remove_frag ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol___qdf_nbuf_add_rx_frag: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad __qdf_nbuf_add_rx_frag ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_get_nbuf_valid_frag: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_get_nbuf_valid_frag ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_nbuf_add_frag_debug: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_nbuf_add_frag_debug ; .previous");

// source line 158
#[inline(always)]
unsafe extern "C" fn __qdf_nbuf_get_ip_offset(mut data: *mut u8) -> u8 {
    let mut ether_type: u16 = (*((((data).wrapping_offset(((12 as i32)) as isize)) as *mut u16)));
    if core::hint::unlikely(((((ether_type) as i32)) == ((129 as i32)))) {
        return (((18 as i32)) as u8);
    } else {
        if core::hint::unlikely(((((ether_type) as i32)) == ((43144 as i32)))) {
            return (((22 as i32)) as u8);
        }
    }
    return (((14 as i32)) as u8);
}

// source line 173
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_nonlinear_data(mut skb: *mut sk_buff) -> *mut u8 {
    if (__qdf_nbuf_get_nr_frags(skb)) != 0 {
        return ((__qdf_nbuf_get_frag_addr(skb, (0 as u8))) as *mut u8);
    }
    if __qdf_nbuf_has_fraglist(skb) {
        let mut buf: *mut sk_buff = __qdf_nbuf_get_ext_list(skb);
        if !(buf).is_null() {
            return __qdf_nbuf_data(buf);
        }
    }
    return __qdf_nbuf_data(skb);
}

// source line 189
#[inline(always)]
unsafe extern "C" fn __qdf_nbuf_calc_80211_hdr_len(mut data: *mut u8) -> u8 {
    let mut subtype: u8 = 0 as u8;
    let mut dot11hdr: *mut qdf_dot11_frame = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_dot11_frame);
    let mut hdr_len: u8 = (0 as u8);
    dot11hdr = ((data) as *mut qdf_dot11_frame);
    subtype = (((((((*((((&raw mut (*(dot11hdr)).i_fc)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) & ((240 as i32)))) as u8);
    { let __old = hdr_len; let __nv = __old.wrapping_add((((24u64)) as u8)); hdr_len = __nv; __nv };
    if (((((subtype) as i32)) & ((128 as i32)))) != 0 {
        let mut qos_ctrl: u8 = (*((data).wrapping_offset(((24u64)) as isize)));
        if (((((qos_ctrl) as i32)) & ((128 as i32)))) != 0 {
            { let __old = hdr_len; let __nv = __old.wrapping_add((((16 as i32)) as u8)); hdr_len = __nv; __nv };
        } else {
            { let __old = hdr_len; let __nv = __old.wrapping_add((((2 as i32)) as u8)); hdr_len = __nv; __nv };
        }
    }
    if ((((((*((((&raw mut (*(dot11hdr)).i_fc)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) & ((128 as i32)))) != 0 {
        { let __old = hdr_len; let __nv = __old.wrapping_add((((4 as i32)) as u8)); hdr_len = __nv; __nv };
    }
    if ((((((*((((&raw mut (*(dot11hdr)).i_fc)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) & ((64 as i32)))) != 0 {
        { let __old = hdr_len; let __nv = __old.wrapping_add((((8 as i32)) as u8)); hdr_len = __nv; __nv };
    }
    return hdr_len;
}

// source line 221
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_get_ether_type(mut data: *mut u8) -> u16 {
    let mut ether_type: u16 = (*((((data).wrapping_offset(((12 as i32)) as isize)) as *mut u16)));
    if core::hint::unlikely(((((ether_type) as i32)) == ((129 as i32)))) {
        ether_type = (*((((data).wrapping_offset(((16 as i32)) as isize)) as *mut u16)));
    } else {
        if core::hint::unlikely(((((ether_type) as i32)) == ((43144 as i32)))) {
            ether_type = (*((((data).wrapping_offset(((20 as i32)) as isize)) as *mut u16)));
        }
    }
    return ether_type;
}

// source line 240
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_get_dot11_type(mut data: *mut u8) -> u16 {
    let mut dot11_type: u16 = 0 as u16;
    let mut dot11_hdr_offset: u8 = __qdf_nbuf_calc_80211_hdr_len(data);
    dot11_type = (*(((((data).wrapping_offset((((dot11_hdr_offset) as i32)) as isize)).wrapping_offset(((6 as i32)) as isize)) as *mut u16)));
    return dot11_type;
}

// source line 253
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_nbuf_tx_desc_count_display() {
    __qdf_trace_noop((((56 as i32)) as u32), ((b"Current Snapshot of the Driver:\0".as_ptr()) as *const u8));
    __qdf_trace_noop((((56 as i32)) as u32), ((b"Data Packets:\0".as_ptr()) as *const u8));
    __qdf_trace_noop((((56 as i32)) as u32), ((b"HDD %d TXRX_Q %d TXRX %d HTT %d\0".as_ptr()) as *const u8), (((*((((&raw mut (nbuf_tx_data))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))).wrapping_sub((((((*((((&raw mut (nbuf_tx_data))) as *mut u32)).wrapping_offset(((4 as i32)) as isize))).wrapping_add((*((((&raw mut (nbuf_tx_data))) as *mut u32)).wrapping_offset(((2 as i32)) as isize))))).wrapping_sub((*((((&raw mut (nbuf_tx_data))) as *mut u32)).wrapping_offset(((3 as i32)) as isize)))))), (((*((((&raw mut (nbuf_tx_data))) as *mut u32)).wrapping_offset(((2 as i32)) as isize))).wrapping_sub((*((((&raw mut (nbuf_tx_data))) as *mut u32)).wrapping_offset(((3 as i32)) as isize)))), (((*((((&raw mut (nbuf_tx_data))) as *mut u32)).wrapping_offset(((4 as i32)) as isize))).wrapping_sub((*((((&raw mut (nbuf_tx_data))) as *mut u32)).wrapping_offset(((5 as i32)) as isize)))), (((*((((&raw mut (nbuf_tx_data))) as *mut u32)).wrapping_offset(((5 as i32)) as isize))).wrapping_sub((*((((&raw mut (nbuf_tx_data))) as *mut u32)).wrapping_offset(((6 as i32)) as isize)))));
    __qdf_trace_noop((((56 as i32)) as u32), ((b" HTC %d  HIF %d CE %d TX_COMP %d\0".as_ptr()) as *const u8), (((*((((&raw mut (nbuf_tx_data))) as *mut u32)).wrapping_offset(((6 as i32)) as isize))).wrapping_sub((*((((&raw mut (nbuf_tx_data))) as *mut u32)).wrapping_offset(((7 as i32)) as isize)))), (((*((((&raw mut (nbuf_tx_data))) as *mut u32)).wrapping_offset(((7 as i32)) as isize))).wrapping_sub((*((((&raw mut (nbuf_tx_data))) as *mut u32)).wrapping_offset(((8 as i32)) as isize)))), (((*((((&raw mut (nbuf_tx_data))) as *mut u32)).wrapping_offset(((8 as i32)) as isize))).wrapping_sub((*((((&raw mut (nbuf_tx_data))) as *mut u32)).wrapping_offset(((9 as i32)) as isize)))), (*((((&raw mut (nbuf_tx_data))) as *mut u32)).wrapping_offset(((9 as i32)) as isize)));
    __qdf_trace_noop((((56 as i32)) as u32), ((b"Mgmt Packets:\0".as_ptr()) as *const u8));
    __qdf_trace_noop((((56 as i32)) as u32), ((b"TXRX_Q %d TXRX %d HTT %d HTC %d HIF %d CE %d TX_COMP %d\0".as_ptr()) as *const u8), (((*((((&raw mut (nbuf_tx_mgmt))) as *mut u32)).wrapping_offset(((2 as i32)) as isize))).wrapping_sub((*((((&raw mut (nbuf_tx_mgmt))) as *mut u32)).wrapping_offset(((3 as i32)) as isize)))), (((*((((&raw mut (nbuf_tx_mgmt))) as *mut u32)).wrapping_offset(((4 as i32)) as isize))).wrapping_sub((*((((&raw mut (nbuf_tx_mgmt))) as *mut u32)).wrapping_offset(((5 as i32)) as isize)))), (((*((((&raw mut (nbuf_tx_mgmt))) as *mut u32)).wrapping_offset(((5 as i32)) as isize))).wrapping_sub((*((((&raw mut (nbuf_tx_mgmt))) as *mut u32)).wrapping_offset(((6 as i32)) as isize)))), (((*((((&raw mut (nbuf_tx_mgmt))) as *mut u32)).wrapping_offset(((6 as i32)) as isize))).wrapping_sub((*((((&raw mut (nbuf_tx_mgmt))) as *mut u32)).wrapping_offset(((7 as i32)) as isize)))), (((*((((&raw mut (nbuf_tx_mgmt))) as *mut u32)).wrapping_offset(((7 as i32)) as isize))).wrapping_sub((*((((&raw mut (nbuf_tx_mgmt))) as *mut u32)).wrapping_offset(((8 as i32)) as isize)))), (((*((((&raw mut (nbuf_tx_mgmt))) as *mut u32)).wrapping_offset(((8 as i32)) as isize))).wrapping_sub((*((((&raw mut (nbuf_tx_mgmt))) as *mut u32)).wrapping_offset(((9 as i32)) as isize)))), (*((((&raw mut (nbuf_tx_mgmt))) as *mut u32)).wrapping_offset(((9 as i32)) as isize)));
}

// source line 301
#[inline(always)]
unsafe extern "C" fn qdf_nbuf_tx_desc_count_update(mut packet_type: u8, mut current_state: u8) {
    match ((((packet_type) as i32)) as i128) {
        2 => '__kf_sw_1: {
            { let __lp = ((((((&raw mut (nbuf_tx_mgmt))) as *mut u32)).wrapping_offset((current_state) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            { let __lp = ((((((&raw mut (nbuf_tx_data))) as *mut u32)).wrapping_offset((current_state) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
}

// source line 316
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_nbuf_tx_desc_count_clear() {
    memset((((((&raw mut (nbuf_tx_mgmt))) as *mut u32)) as *mut core::ffi::c_void), (0 as i32), (48u64));
    memset((((((&raw mut (nbuf_tx_data))) as *mut u32)) as *mut core::ffi::c_void), (0 as i32), (48u64));
}

// source line 323
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_nbuf_set_state(mut nbuf: *mut sk_buff, mut current_state: u8) {
    let mut packet_type: u8 = __anon_rec_a55ed686e158::__bf_get_packet_track((((&raw mut (((*((((((&raw mut (*(nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).tx).trace)) as *const __anon_rec_a55ed686e158));
    if ((((((packet_type) as i32)) != ((1 as i32)))) && (((((packet_type) as i32)) != ((2 as i32))))) {
        return;
    }
    __anon_rec_a55ed686e158::__bf_set_packet_state((((&raw mut (((*((((((&raw mut (*(nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).tx).trace)) as *mut __anon_rec_a55ed686e158), current_state);
    qdf_nbuf_tx_desc_count_update(packet_type, current_state);
}

// source line 351
#[inline(always)]
unsafe extern "C" fn __qdf_nbuf_start_replenish_timer() {
    qdf_atomic_inc((((&raw mut (alloc_track_timer).alloc_fail_cnt)) as *mut atomic_t));
    if ((qdf_mc_timer_get_current_state((((&raw mut (alloc_track_timer).track_timer)) as *mut qdf_mc_timer_s))) != ((((21 as i32)) as u32))) {
        qdf_mc_timer_start((((&raw mut (alloc_track_timer).track_timer)) as *mut qdf_mc_timer_s), (((5000 as i32)) as u32));
    }
}

// source line 367
#[inline(always)]
unsafe extern "C" fn __qdf_nbuf_stop_replenish_timer() {
    if ((qdf_atomic_read((((&raw mut (alloc_track_timer).alloc_fail_cnt)) as *mut atomic_t))) == ((0 as i32))) {
        return;
    }
    qdf_atomic_set((((&raw mut (alloc_track_timer).alloc_fail_cnt)) as *mut atomic_t), (0 as i32));
    if ((qdf_mc_timer_get_current_state((((&raw mut (alloc_track_timer).track_timer)) as *mut qdf_mc_timer_s))) == ((((21 as i32)) as u32))) {
        qdf_mc_timer_stop((((&raw mut (alloc_track_timer).track_timer)) as *mut qdf_mc_timer_s));
    }
}

// source line 386
unsafe extern "C" fn qdf_replenish_expire_handler(mut arg: *mut core::ffi::c_void) {
    if ((qdf_atomic_read((((&raw mut (alloc_track_timer).alloc_fail_cnt)) as *mut atomic_t))) > ((50 as i32))) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ERROR: NBUF allocation timer expired Fail count %d\0".as_ptr()) as *const u8), ((b"qdf_replenish_expire_handler\0".as_ptr()) as *const u8), qdf_atomic_read((((&raw mut (alloc_track_timer).alloc_fail_cnt)) as *mut atomic_t)));
    }
}

// source line 397
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_init_replenish_timer() {
    qdf_mc_timer_init((((&raw mut (alloc_track_timer).track_timer)) as *mut qdf_mc_timer_s), (0 as u32), Some(qdf_replenish_expire_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
}

// source line 403
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_deinit_replenish_timer() {
    __qdf_nbuf_stop_replenish_timer();
    qdf_mc_timer_destroy((((&raw mut (alloc_track_timer).track_timer)) as *mut qdf_mc_timer_s));
}

// source line 409
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_nbuf_stop_replenish_timer() {
    __qdf_nbuf_stop_replenish_timer();
}

// source line 545
#[inline(always)]
unsafe extern "C" fn qdf_nbuf_set_defaults(mut skb: *mut sk_buff, mut align: i32, mut reserve: i32) {
    let mut offset: u64 = 0 as u64;
    memset((((((&raw mut (*(skb)).cb)) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (48u64));
    (*(skb)).dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
    __anon_rec_099dc4e4abc5::__bf_set_flag_efrag((((&raw mut ((((*((((((&raw mut (*(skb)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).tx).flags).bits)) as *mut __anon_rec_099dc4e4abc5), (((1 as i32)) as u8));
    __anon_rec_099dc4e4abc5::__bf_set_flag_nbuf((((&raw mut ((((*((((((&raw mut (*(skb)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).tx).flags).bits)) as *mut __anon_rec_099dc4e4abc5), (((1 as i32)) as u8));
    if (align) != 0 {
        offset = { let __a: u64 = (((*(skb)).data) as u64); let __b: u64 = ((align) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
        if (offset) != 0 {
            skb_reserve(skb, ((((((align) as u64)).wrapping_sub(offset))) as i32));
        }
    }
    skb_reserve(skb, reserve);
    qdf_nbuf_count_inc(skb);
}

// source line 639
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_alloc(mut osdev: *mut __qdf_device, mut size: u64, mut reserve: i32, mut align: i32, mut prio: i32, mut func: *const u8, mut line: u32) -> *mut sk_buff {
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut flags: i32 = 0 as i32;
    let mut _flags: u64 = 0 as u64;
    let mut __ticks: u64 = 0 as u64;
    let mut rate_limited: bool = false;
    '__lbl_skb_alloc: {
        flags = (((3264 as u32)) as i32);
        if (align) != 0 {
            { let __old = size; let __nv = __old.wrapping_add(((((align).wrapping_sub((1 as i32)))) as u64)); size = __nv; __nv };
        }
        if (((((((((preempt_count()) as u64)) & ((4278255360 as u64)))) != 0) || (((({ let mut _flags: u64 = 0 as u64;
{
    (1 as i32);
    _flags = arch_local_save_flags();
}
{ (1 as i32);
arch_irqs_disabled_flags(_flags) } }) as i32)) != 0))) || (((preempt_count()) != ((0 as i32))))) {
            flags = (((2080 as u32)) as i32);
        }
        skb = alloc_skb(((size) as u32), ((flags) as u32));
        if !(skb).is_null() {
            break '__lbl_skb_alloc;
        }
        skb = pld_nbuf_pre_alloc(size);
        if (!(!(skb).is_null())) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"NBUF alloc failed %zuB @ %s:%d\0".as_ptr()) as *const u8), size, func, line);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            __qdf_nbuf_start_replenish_timer();
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
        }
        __qdf_nbuf_stop_replenish_timer();
    } // label: skb_alloc
    qdf_nbuf_set_defaults(skb, align, reserve);
    return skb;
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff)
}

// source line 678
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_frag_alloc(mut osdev: *mut __qdf_device, mut size: u64, mut reserve: i32, mut align: i32, mut prio: i32, mut func: *const u8, mut line: u32) -> *mut sk_buff {
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut flags: i32 = 0 as i32;
    let mut atomic: bool = false;
    let mut _flags: u64 = 0 as u64;
    let mut __ticks: u64 = 0 as u64;
    let mut rate_limited: bool = false;
    '__lbl_skb_alloc: {
        flags = (((2240 as u32)) as i32);
        atomic = ((0 as i32)) != 0;
        if (align) != 0 {
            { let __old = size; let __nv = __old.wrapping_add(((((align).wrapping_sub((1 as i32)))) as u64)); size = __nv; __nv };
        }
        if (((((((((preempt_count()) as u64)) & ((4278255360 as u64)))) != 0) || (((({ let mut _flags: u64 = 0 as u64;
{
    (1 as i32);
    _flags = arch_local_save_flags();
}
{ (1 as i32);
arch_irqs_disabled_flags(_flags) } }) as i32)) != 0))) || (((preempt_count()) != ((0 as i32))))) {
            atomic = ((1 as i32)) != 0;
            flags = (((2080 as u32)) as i32);
            flags = ((((((flags) as u32)) & ((!((((2048 as u64)) as u32)))))) as i32);
        }
        skb = __netdev_alloc_skb((core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device), ((size) as u32), ((flags) as u32));
        if !(skb).is_null() {
            break '__lbl_skb_alloc;
        }
        if core::hint::likely((!(atomic))) {
            { let __old = flags; let __nv = (__old | ((((((1024 as u64)) as u32)) as i32))); flags = __nv; __nv };
        }
        skb = alloc_skb(((size) as u32), ((flags) as u32));
        if !(skb).is_null() {
            break '__lbl_skb_alloc;
        }
        skb = pld_nbuf_pre_alloc(size);
        if (!(!(skb).is_null())) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"NBUF alloc failed %zuB @ %s:%d\0".as_ptr()) as *const u8), size, func, line);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            __qdf_nbuf_start_replenish_timer();
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
        }
        __qdf_nbuf_stop_replenish_timer();
    } // label: skb_alloc
    qdf_nbuf_set_defaults(skb, align, reserve);
    return skb;
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff)
}

// source line 734
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_alloc_no_recycler(mut size: u64, mut reserve: i32, mut align: i32, mut func: *const u8, mut line: u32) -> *mut sk_buff {
    let mut nbuf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut offset: u64 = 0 as u64;
    '__lbl_ret_nbuf: {
        if (align) != 0 {
            { let __old = size; let __nv = __old.wrapping_add(((((align).wrapping_sub((1 as i32)))) as u64)); size = __nv; __nv };
        }
        nbuf = alloc_skb(((size) as u32), (2080 as u32));
        if (!(!(nbuf).is_null())) {
            break '__lbl_ret_nbuf;
        }
        memset((((((&raw mut (*(nbuf)).cb)) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (48u64));
        skb_reserve(nbuf, reserve);
        if (align) != 0 {
            offset = { let __a: u64 = (((*(nbuf)).data) as u64); let __b: u64 = ((align) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
            if (offset) != 0 {
                skb_reserve(nbuf, ((((((align) as u64)).wrapping_sub(offset))) as i32));
            }
        }
        qdf_nbuf_count_inc(nbuf);
    } // label: ret_nbuf
    return nbuf;
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff)
}

// source line 765
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_free(mut skb: *mut sk_buff) {
    if (pld_nbuf_pre_alloc_free(skb)) != 0 {
        return;
    }
    qdf_nbuf_frag_count_dec(skb);
    qdf_nbuf_count_dec(skb);
    if (nbuf_free_cb).is_some() {
        ((nbuf_free_cb).unwrap_unchecked())(skb);
    } else {
        dev_consume_skb_any(skb);
    }
}

// source line 785
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_clone(mut skb: *mut sk_buff) -> *mut sk_buff {
    let mut skb_new: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    skb_new = skb_clone(skb, (2080 as u32));
    if !(skb_new).is_null() {
        qdf_nbuf_frag_count_inc(skb_new);
        qdf_nbuf_count_inc(skb_new);
    }
    return skb_new;
}

// source line 800
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_page_frag_alloc(mut osdev: *mut __qdf_device, mut size: u64, mut reserve: i32, mut align: i32, mut pf_cache: *mut page_frag_cache, mut func: *const u8, mut line: u32) -> *mut sk_buff {
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut frag_data: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut orig_size: u64 = 0 as u64;
    let mut flags: i32 = 0 as i32;
    let mut __UNIQUE_ID_x__1177: i32 = 0 as i32;
    let mut __UNIQUE_ID_y__1178: i32 = 0 as i32;
    let mut _flags: u64 = 0 as u64;
    let mut __ticks: u64 = 0 as u64;
    let mut rate_limited: bool = false;
    let mut __UNIQUE_ID_x__1180: i32 = 0 as i32;
    let mut __UNIQUE_ID_y__1181: i32 = 0 as i32;
    let mut __ticks__2: u64 = 0 as u64;
    let mut rate_limited__3: bool = false;
    '__lbl_skb_alloc: {
        orig_size = size;
        flags = (((3264 as u32)) as i32);
        if (align) != 0 {
            { let __old = size; let __nv = __old.wrapping_add(((((align).wrapping_sub((1 as i32)))) as u64)); size = __nv; __nv };
        }
        { let __old = size; let __nv = __old.wrapping_add((({ let mut __UNIQUE_ID_x__1177: i32 = (32 as i32);
let mut __UNIQUE_ID_y__1178: i32 = (64 as i32);
{
    {
    }
}
(if ((__UNIQUE_ID_x__1177) > (__UNIQUE_ID_y__1178)) { __UNIQUE_ID_x__1177 } else { __UNIQUE_ID_y__1178 }) }) as u64)); size = __nv; __nv };
        { let __old = size; let __nv = __old.wrapping_add((320 as u64)); size = __nv; __nv };
        size = ((((size).wrapping_add((63 as u64)))) & ((!((63 as u64)))));
        if (((((((((preempt_count()) as u64)) & ((4278255360 as u64)))) != 0) || (((({ let mut _flags: u64 = 0 as u64;
{
    (1 as i32);
    _flags = arch_local_save_flags();
}
{ (1 as i32);
arch_irqs_disabled_flags(_flags) } }) as i32)) != 0))) || (((preempt_count()) != ((0 as i32))))) {
            flags = (((2080 as u32)) as i32);
        }
        frag_data = page_frag_alloc(pf_cache, ((size) as u32), ((flags) as u32));
        if (!(!(frag_data).is_null())) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"page frag alloc failed %zuB @ %s:%d\0".as_ptr()) as *const u8), size, func, line);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            return __qdf_nbuf_alloc(osdev, orig_size, reserve, align, (0 as i32), func, line);
        }
        skb = build_skb(frag_data, ((size) as u32));
        if !(skb).is_null() {
            skb_reserve(skb, { let mut __UNIQUE_ID_x__1180: i32 = (32 as i32);
let mut __UNIQUE_ID_y__1181: i32 = (64 as i32);
{
    {
    }
}
(if ((__UNIQUE_ID_x__1180) > (__UNIQUE_ID_y__1181)) { __UNIQUE_ID_x__1180 } else { __UNIQUE_ID_y__1181 }) });
            break '__lbl_skb_alloc;
        }
        page_frag_free(frag_data);
        size = ((((orig_size).wrapping_add(((align) as u64)))).wrapping_sub((((1 as i32)) as u64)));
        skb = pld_nbuf_pre_alloc(size);
        if (!(!(skb).is_null())) {
            { static mut __last_ticks__1: u64 = 0 as u64;
let mut __ticks__2: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__3: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__1).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__2))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"NBUF alloc failed %zuB @ %s:%d\0".as_ptr()) as *const u8), size, func, line);
    __last_ticks__1 = __ticks__2;
    rate_limited__3 = ((0 as i32)) != 0;
}
rate_limited__3 };
            __qdf_nbuf_start_replenish_timer();
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
        }
        __qdf_nbuf_stop_replenish_timer();
    } // label: skb_alloc
    qdf_nbuf_set_defaults(skb, align, reserve);
    return skb;
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff)
}

// source line 858
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_page_pool_alloc(mut osdev: *mut __qdf_device, mut size: u64, mut reserve: i32, mut align: i32, mut pp: *mut page_pool, mut offset: *mut u32, mut func: *const u8, mut line: u32) -> *mut sk_buff {
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut page: *mut page = (core::ptr::null_mut::<core::ffi::c_void>() as *mut page);
    let mut max_size: u64 = (((4096 as u64)) << ((((*(pp)).p).order) as u32));
    if (align) != 0 {
        { let __old = size; let __nv = __old.wrapping_add(((((align).wrapping_sub((1 as i32)))) as u64)); size = __nv; __nv };
    }
    size = ((((((size).wrapping_add((63 as u64)))) & ((!((63 as u64)))))).wrapping_add((320 as u64)));
    if ((size) > (max_size)) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    }
    (*(offset)) = (0 as u32);
    page = qdf_page_pool_alloc_frag(pp, offset, size);
    if (!(!(page).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"failed to alloc page pool buffer %zuB @ %s:%d\0".as_ptr()) as *const u8), size, func, line);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    }
    skb = napi_build_skb((((lowmem_page_address(((page) as *const page))) as *mut u8).wrapping_offset(((*(offset))) as isize) as *mut core::ffi::c_void), ((size) as u32));
    if (!(!(skb).is_null())) {
        qdf_page_pool_put_page(pp, page, ((0 as i32)) != 0);
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"failed to build skb %zuB @ %s:%d\0".as_ptr()) as *const u8), size, func, line);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    }
    skb_mark_for_recycle(skb);
    qdf_nbuf_set_defaults(skb, align, reserve);
    return skb;
}

// source line 917
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_dev_kfree_list(mut nbuf_queue_head: *mut sk_buff_head) {
}

// source line 1460
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_map(mut osdev: *mut __qdf_device, mut skb: *mut sk_buff, mut dir: u32) -> u32 {
    return __qdf_nbuf_map_single(osdev, skb, dir);
}

// source line 1468
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_unmap(mut osdev: *mut __qdf_device, mut skb: *mut sk_buff, mut dir: u32) {
    __qdf_nbuf_unmap_single(osdev, skb, dir);
}

// source line 1496
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_map_single(mut osdev: *mut __qdf_device, mut buf: *mut sk_buff, mut dir: u32) -> u32 {
    let mut paddr: u64 = 0 as u64;
    let mut ret: u32 = 0 as u32;
    if qdf_skip_dma_map_unmap(osdev, buf, dir) {
        dma_sync_single_for_device((*(osdev)).dev, ((*((((((&raw mut (*(buf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).paddr).dma_addr, ((((((((skb_end_pointer(((buf) as *const sk_buff))) as usize as isize).wrapping_sub(((*(buf)).data) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), __qdf_dma_dir_to_os(dir));
        return (0 as u32);
    }
    ((*((((((&raw mut (*(buf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).paddr).dma_addr = { let __v: u64 = dma_map_single_attrs((*(osdev)).dev, (((*(buf)).data) as *mut core::ffi::c_void), ((((((((skb_end_pointer(((buf) as *const sk_buff))) as usize as isize).wrapping_sub(((*(buf)).data) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), __qdf_dma_dir_to_os(dir), (0 as u64)); paddr = __v; __v };
    ret = (((if (dma_mapping_error((*(osdev)).dev, paddr)) != 0 { (16 as i32) } else { (0 as i32) })) as u32);
    if (((0 as u32)) == (ret)) {
        __qdf_record_nbuf_nbytes(((__qdf_nbuf_get_end_offset(buf)) as i32), dir, ((1 as i32)) != 0);
    }
    return ret;
}

// source line 1531
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_unmap_single(mut osdev: *mut __qdf_device, mut buf: *mut sk_buff, mut dir: u32) {
    if qdf_skip_dma_map_unmap(osdev, buf, dir) {
        dma_sync_single_for_cpu((*(osdev)).dev, ((*((((((&raw mut (*(buf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).paddr).dma_addr, ((((((((skb_end_pointer(((buf) as *const sk_buff))) as usize as isize).wrapping_sub(((*(buf)).data) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), __qdf_dma_dir_to_os(dir));
        return;
    }
    if (((*((((((&raw mut (*(buf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).paddr).dma_addr) != 0 {
        __qdf_record_nbuf_nbytes(((__qdf_nbuf_get_end_offset(buf)) as i32), dir, ((0 as i32)) != 0);
        dma_unmap_single_attrs((*(osdev)).dev, ((*((((((&raw mut (*(buf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).paddr).dma_addr, ((((((((skb_end_pointer(((buf) as *const sk_buff))) as usize as isize).wrapping_sub(((*(buf)).data) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64), __qdf_dma_dir_to_os(dir), (0 as u64));
    }
}

// source line 1552
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_set_rx_cksum(mut skb: *mut sk_buff, mut cksum: *mut qdf_nbuf_rx_cksum_t) -> u32 {
    match (((*(cksum)).l4_result) as i128) {
        0 => '__kf_sw_1: {
            sk_buff::__bf_set_ip_summed(((skb) as *mut sk_buff), (0 as u8));
            break '__kf_sw_1;
        },
        32 => '__kf_sw_1: {
            sk_buff::__bf_set_ip_summed(((skb) as *mut sk_buff), (((1 as i32)) as u8));
            sk_buff::__bf_set_csum_level(((skb) as *mut sk_buff), (((*(cksum)).csum_level) as u8));
            break '__kf_sw_1;
        },
        16 => '__kf_sw_1: {
            sk_buff::__bf_set_ip_summed(((skb) as *mut sk_buff), (((3 as i32)) as u8));
            (*(skb)).csum = (*(cksum)).val;
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013Unknown checksum type\n\0".as_ptr()) as *const u8)) };
            return (((11 as i32)) as u32);
        },
    }
    return (0 as u32);
}

// source line 1575
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_get_tx_cksum(mut skb: *mut sk_buff) -> u32 {
    match ((((sk_buff::__bf_get_ip_summed(((skb) as *const sk_buff))) as i32)) as i128) {
        0 => '__kf_sw_1: {
            return (0 as u32);
        },
        3 => '__kf_sw_1: {
            return (((2 as i32)) as u32);
        },
        2 => '__kf_sw_1: {
            return (((3 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            return (0 as u32);
        },
    }
    0 as u32
}

// source line 1590
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_get_tid(mut skb: *mut sk_buff) -> u8 {
    return (((*(skb)).priority) as u8);
}

// source line 1596
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_set_tid(mut skb: *mut sk_buff, mut tid: u8) {
    (*(skb)).priority = ((tid) as u32);
}

// source line 1602
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_get_exemption_type(mut skb: *mut sk_buff) -> u8 {
    return (0 as u8);
}

// source line 1608
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_reg_trace_cb(mut cb_func_ptr: Option<unsafe extern "C" fn(*mut u8)>) {
    qdf_trace_update_cb = cb_func_ptr;
}

// source line 1615
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_data_get_dhcp_subtype(mut data: *mut u8) -> u32 {
    let mut subtype: u32 = (0 as u32);
    if (((((((*(data).wrapping_offset(((282 as i32)) as isize))) as i32)) == ((53 as i32)))) && ((((((*(data).wrapping_offset(((283 as i32)) as isize))) as i32)) == ((1 as i32))))) {
        match (((((*(data).wrapping_offset(((284 as i32)) as isize))) as i32)) as i128) {
            1 => '__kf_sw_1: {
                subtype = (((5 as i32)) as u32);
                break '__kf_sw_1;
            },
            3 => '__kf_sw_1: {
                subtype = (((6 as i32)) as u32);
                break '__kf_sw_1;
            },
            2 => '__kf_sw_1: {
                subtype = (((7 as i32)) as u32);
                break '__kf_sw_1;
            },
            5 => '__kf_sw_1: {
                subtype = (((8 as i32)) as u32);
                break '__kf_sw_1;
            },
            6 => '__kf_sw_1: {
                subtype = (((9 as i32)) as u32);
                break '__kf_sw_1;
            },
            7 => '__kf_sw_1: {
                subtype = (((10 as i32)) as u32);
                break '__kf_sw_1;
            },
            8 => '__kf_sw_1: {
                subtype = (((11 as i32)) as u32);
                break '__kf_sw_1;
            },
            4 => '__kf_sw_1: {
                subtype = (((12 as i32)) as u32);
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                break '__kf_sw_1;
            },
        }
    }
    return subtype;
}

// source line 1682
#[inline(always)]
unsafe extern "C" fn __qdf_nbuf_data_get_eapol_key(mut data: *mut u8) -> u32 {
    let mut key_info: u16 = 0 as u16;
    let mut key_data_length: u16 = 0 as u16;
    let mut subtype: u32 = 0 as u32;
    let mut key_nonce: *mut u64 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64);
    let mut pairwise: bool = false;
    key_info = ((((__fswab16((*((((data).wrapping_offset(((19 as i32)) as isize)) as *mut u16))))) as i32)) as u16);
    key_data_length = ((((__fswab16((*((((data).wrapping_offset(((111 as i32)) as isize)) as *mut u16))))) as i32)) as u16);
    key_nonce = (((data).wrapping_offset(((31 as i32)) as isize)) as *mut u64);
    pairwise = (((((key_info) as u64)) & ((8 as u64)))) != 0;
    if (((((key_info) as u64)) & ((128 as u64)))) != 0 {
        if (((((key_info) as u64)) & ((4352 as u64)))) != 0 {
            subtype = (((if (((pairwise) as i32)) != 0 { (3 as i32) } else { (60 as i32) })) as u32);
        } else {
            subtype = (((1 as i32)) as u32);
        }
    } else {
        if ((((((key_data_length) as i32)) == ((0 as i32)))) || ((!(((((((((*(key_nonce))) != 0) || (((*((key_nonce).wrapping_offset(((1 as i32)) as isize)))) != 0))) || (((*((key_nonce).wrapping_offset(((2 as i32)) as isize)))) != 0))) || (((*((key_nonce).wrapping_offset(((3 as i32)) as isize)))) != 0)))))) {
            subtype = (((if (((pairwise) as i32)) != 0 { (4 as i32) } else { (61 as i32) })) as u32);
        } else {
            subtype = (((2 as i32)) as u32);
        }
    }
    return subtype;
}

// source line 1724
#[inline(always)]
unsafe extern "C" fn __qdf_nbuf_data_get_exp_msg_type(mut data: *mut u8, mut code: u8) -> u32 {
    let mut msg_type: u8 = 0 as u8;
    let mut opcode: u8 = (*((data).wrapping_offset(((30 as i32)) as isize)));
    match ((((opcode) as i32)) as i128) {
        1 => '__kf_sw_1: {
            return (((55 as i32)) as u32);
        },
        2 => '__kf_sw_1: {
            return (((56 as i32)) as u32);
        },
        3 => '__kf_sw_1: {
            return (((57 as i32)) as u32);
        },
        4 => '__kf_sw_1: {
            msg_type = (*((data).wrapping_offset(((41 as i32)) as isize)));
            match ((((msg_type) as i32)) as i128) {
                4 => '__kf_sw_2: {
                    return (((47 as i32)) as u32);
                },
                5 => '__kf_sw_2: {
                    return (((48 as i32)) as u32);
                },
                7 => '__kf_sw_2: {
                    return (((49 as i32)) as u32);
                },
                8 => '__kf_sw_2: {
                    return (((50 as i32)) as u32);
                },
                9 => '__kf_sw_2: {
                    return (((51 as i32)) as u32);
                },
                10 => '__kf_sw_2: {
                    return (((52 as i32)) as u32);
                },
                11 => '__kf_sw_2: {
                    return (((53 as i32)) as u32);
                },
                12 => '__kf_sw_2: {
                    return (((54 as i32)) as u32);
                },
                _ => '__kf_sw_2: {
                    break '__kf_sw_2;
                },
            }
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            return (((58 as i32)) as u32);
        },
        6 => '__kf_sw_1: {
            return (((59 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    match ((((code) as i32)) as i128) {
        1 => '__kf_sw_3: {
            return (((36 as i32)) as u32);
        },
        2 => '__kf_sw_3: {
            return (((37 as i32)) as u32);
        },
        _ => '__kf_sw_3: {
            return (0 as u32);
        },
    }
    0 as u32
}

// source line 1784
#[inline(always)]
unsafe extern "C" fn __qdf_nbuf_data_get_eap_type(mut data: *mut u8, mut code: u8) -> u32 {
    let mut r#type: u8 = (*((data).wrapping_offset(((22 as i32)) as isize)));
    let __kf_sw_s_1: usize = match ((((r#type) as i32)) as i128) {
        254 => 0,
        1 => 1,
        _ => 2,
    };
    '__kf_sw_1: {
        if __kf_sw_s_1 <= 0 {
            return __qdf_nbuf_data_get_exp_msg_type(data, code);
        }
        if __kf_sw_s_1 <= 1 {
            match ((((code) as i32)) as i128) {
                1 => '__kf_sw_2: {
                    return (((45 as i32)) as u32);
                },
                2 => '__kf_sw_2: {
                    return (((46 as i32)) as u32);
                },
                _ => '__kf_sw_2: {
                    return (0 as u32);
                },
            }
        }
        if __kf_sw_s_1 <= 2 {
            match ((((code) as i32)) as i128) {
                1 => '__kf_sw_3: {
                    return (((36 as i32)) as u32);
                },
                2 => '__kf_sw_3: {
                    return (((37 as i32)) as u32);
                },
                _ => '__kf_sw_3: {
                    return (0 as u32);
                },
            }
        }
    }
    0 as u32
}

// source line 1819
#[inline(always)]
unsafe extern "C" fn __qdf_nbuf_data_get_eap_code(mut data: *mut u8) -> u32 {
    let mut code: u8 = (*((data).wrapping_offset(((18 as i32)) as isize)));
    match ((((code) as i32)) as i128) {
        1 | 2 => '__kf_sw_1: {
            return __qdf_nbuf_data_get_eap_type(data, code);
        },
        3 => '__kf_sw_1: {
            return (((38 as i32)) as u32);
        },
        4 => '__kf_sw_1: {
            return (((39 as i32)) as u32);
        },
        5 => '__kf_sw_1: {
            return (((40 as i32)) as u32);
        },
        6 => '__kf_sw_1: {
            return (((41 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            return (0 as u32);
        },
    }
    0 as u32
}

// source line 1841
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_data_get_eapol_subtype(mut data: *mut u8) -> u32 {
    let mut pkt_type: u8 = (*((data).wrapping_offset(((15 as i32)) as isize)));
    match ((((pkt_type) as i32)) as i128) {
        0 => '__kf_sw_1: {
            return __qdf_nbuf_data_get_eap_code(data);
        },
        1 => '__kf_sw_1: {
            return (((42 as i32)) as u32);
        },
        2 => '__kf_sw_1: {
            return (((43 as i32)) as u32);
        },
        3 => '__kf_sw_1: {
            return __qdf_nbuf_data_get_eapol_key(data);
        },
        4 => '__kf_sw_1: {
            return (((44 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            return (0 as u32);
        },
    }
    0 as u32
}

// source line 1864
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_data_get_arp_subtype(mut data: *mut u8) -> u32 {
    let mut subtype: u16 = 0 as u16;
    let mut proto_subtype: u32 = (0 as u32);
    subtype = (*((((data).wrapping_offset(((20 as i32)) as isize)) as *mut u16)));
    match ((((((((((subtype) as i32)) << (((8 as i32)) as u32))) & ((65280 as i32)))) | (((((((subtype) as i32)) >> (((8 as i32)) as u32))) & ((255 as i32)))))) as i128) {
        1 => '__kf_sw_1: {
            proto_subtype = (((13 as i32)) as u32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            proto_subtype = (((14 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return proto_subtype;
}

// source line 1887
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_data_get_icmp_subtype(mut data: *mut u8) -> u32 {
    let mut subtype: u8 = 0 as u8;
    let mut proto_subtype: u32 = (0 as u32);
    subtype = (*((data).wrapping_offset(((34 as i32)) as isize)));
    match ((((subtype) as i32)) as i128) {
        8 => '__kf_sw_1: {
            proto_subtype = (((15 as i32)) as u32);
            break '__kf_sw_1;
        },
        0 => '__kf_sw_1: {
            proto_subtype = (((16 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return proto_subtype;
}

// source line 1910
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_data_get_icmpv6_subtype(mut data: *mut u8) -> u32 {
    let mut subtype: u8 = 0 as u8;
    let mut proto_subtype: u32 = (0 as u32);
    subtype = (*((data).wrapping_offset(((54 as i32)) as isize)));
    match ((((subtype) as i32)) as i128) {
        128 => '__kf_sw_1: {
            proto_subtype = (((17 as i32)) as u32);
            break '__kf_sw_1;
        },
        129 => '__kf_sw_1: {
            proto_subtype = (((18 as i32)) as u32);
            break '__kf_sw_1;
        },
        133 => '__kf_sw_1: {
            proto_subtype = (((19 as i32)) as u32);
            break '__kf_sw_1;
        },
        134 => '__kf_sw_1: {
            proto_subtype = (((20 as i32)) as u32);
            break '__kf_sw_1;
        },
        135 => '__kf_sw_1: {
            proto_subtype = (((21 as i32)) as u32);
            break '__kf_sw_1;
        },
        136 => '__kf_sw_1: {
            proto_subtype = (((22 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return proto_subtype;
}

// source line 1945
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_is_ipv4_last_fragment(mut skb: *mut sk_buff) -> bool {
    if ((((((((((((__fswab16((*(ip_hdr(((skb) as *const sk_buff)))).frag_off)) as i32)) as u16)) as i32)) & ((!((8191 as i32)))))) & ((8192 as i32)))) == ((0 as i32))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 1954
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_is_ipv4_fragment(mut skb: *mut sk_buff) -> bool {
    if (((((((((__fswab16((*(ip_hdr(((skb) as *const sk_buff)))).frag_off)) as i32)) as u16)) as i32)) & ((8192 as i32)))) != 0 {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 1963
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_data_set_ipv4_tos(mut data: *mut u8, mut tos: u8) {
    (*((data).wrapping_offset(((15 as i32)) as isize))) = tos;
}

// source line 1969
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_data_get_ipv4_tos(mut data: *mut u8) -> u8 {
    let mut tos: u8 = (*((data).wrapping_offset(((15 as i32)) as isize)));
    return tos;
}

// source line 1979
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_data_get_ipv4_proto(mut data: *mut u8) -> u8 {
    let mut proto_type: u8 = (*((data).wrapping_offset(((23 as i32)) as isize)));
    return proto_type;
}

// source line 1991
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_data_get_ipv6_tc(mut data: *mut u8) -> u8 {
    let mut hdr: *mut ipv6hdr = (((data).wrapping_offset(((14 as i32)) as isize)) as *mut ipv6hdr);
    return ip6_tclass(ip6_flowinfo(((hdr) as *const ipv6hdr)));
}

// source line 2000
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_data_set_ipv6_tc(mut data: *mut u8, mut tc: u8) {
    let mut hdr: *mut ipv6hdr = (((data).wrapping_offset(((14 as i32)) as isize)) as *mut ipv6hdr);
    ip6_flow_hdr(hdr, ((tc) as u32), ip6_flowlabel(((hdr) as *const ipv6hdr)));
}

// source line 2009
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_data_get_ipv6_proto(mut data: *mut u8) -> u8 {
    let mut proto_type: u8 = (*((data).wrapping_offset(((20 as i32)) as isize)));
    return proto_type;
}

// source line 2018
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_data_is_ipv4_pkt(mut data: *mut u8) -> bool {
    let mut ether_type: u16 = (*((((data).wrapping_offset(((12 as i32)) as isize)) as *mut u16)));
    if ((((ether_type) as i32)) == ((8 as i32))) {
        return ((1 as i32)) != 0;
    } else {
        return ((0 as i32)) != 0;
    }
    false
}

// source line 2032
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_dot11_data_is_ipv4_pkt(mut data: *mut u8) -> bool {
    let mut dot11_type: u16 = __qdf_nbuf_get_dot11_type(data);
    if ((((dot11_type) as i32)) == ((8 as i32))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 2046
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_sock_is_valid_fullsock(mut skb: *mut sk_buff) -> bool {
    if ((!((*(skb)).sk).is_null()) && ((((sk_fullsock((((*(skb)).sk) as *const sock))) as i32)) != 0)) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 2065
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_sock_is_ipv4_pkt(mut skb: *mut sk_buff) -> bool {
    if ((!((*(skb)).sk).is_null()) && (((((((*((*(skb)).sk)).__sk_common).skc_family) as i32)) == ((2 as i32))))) {
        return ((1 as i32)) != 0;
    } else {
        return ((0 as i32)) != 0;
    }
    false
}

// source line 2083
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_sock_is_ipv6_pkt(mut skb: *mut sk_buff) -> bool {
    if ((!((*(skb)).sk).is_null()) && (((((((*((*(skb)).sk)).__sk_common).skc_family) as i32)) == ((10 as i32))))) {
        return ((1 as i32)) != 0;
    } else {
        return ((0 as i32)) != 0;
    }
    false
}

// source line 2099
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_sock_is_udp_pkt(mut skb: *mut sk_buff) -> bool {
    if (((((*((*(skb)).sk)).sk_protocol) as i32)) == ((17 as i32))) {
        return ((1 as i32)) != 0;
    } else {
        return ((0 as i32)) != 0;
    }
    false
}

// source line 2115
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_sock_is_tcp_pkt(mut skb: *mut sk_buff) -> bool {
    if (((((*((*(skb)).sk)).sk_protocol) as i32)) == ((6 as i32))) {
        return ((1 as i32)) != 0;
    } else {
        return ((0 as i32)) != 0;
    }
    false
}

// source line 2124
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_data_is_ipv4_dhcp_pkt(mut data: *mut u8) -> bool {
    let mut sport: u16 = 0 as u16;
    let mut dport: u16 = 0 as u16;
    let mut ipv4_offset: u8 = 0 as u8;
    let mut ipv4_hdr_len: u8 = 0 as u8;
    let mut iphdr: *mut iphdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iphdr);
    if ((((__qdf_nbuf_get_ether_type(data)) as i32)) != ((8 as i32))) {
        return ((0 as i32)) != 0;
    }
    ipv4_offset = __qdf_nbuf_get_ip_offset(data);
    iphdr = (((data).wrapping_offset((((ipv4_offset) as i32)) as isize)) as *mut iphdr);
    ipv4_hdr_len = ((((((iphdr::__bf_get_ihl(((iphdr) as *const iphdr))) as i32)).wrapping_mul((4 as i32)))) as u8);
    sport = (*(((((data).wrapping_offset((((ipv4_offset) as i32)) as isize)).wrapping_offset((((ipv4_hdr_len) as i32)) as isize)) as *mut u16)));
    dport = (*((((((data).wrapping_offset((((ipv4_offset) as i32)) as isize)).wrapping_offset((((ipv4_hdr_len) as i32)) as isize)).wrapping_offset(((2u64)) as isize)) as *mut u16)));
    if ((((((((sport) as i32)) == ((17152 as i32)))) && (((((dport) as i32)) == ((17408 as i32)))))) || (((((((sport) as i32)) == ((17408 as i32)))) && (((((dport) as i32)) == ((17152 as i32))))))) {
        return ((1 as i32)) != 0;
    } else {
        return ((0 as i32)) != 0;
    }
    false
}

// source line 2154
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_dot11_data_is_ipv4_dhcp_pkt(mut data: *mut u8) -> bool {
    let mut sport: u16 = 0 as u16;
    let mut dport: u16 = 0 as u16;
    let mut ipv4_offset: u8 = 0 as u8;
    let mut ipv4_hdr_len: u8 = 0 as u8;
    let mut iphdr: *mut iphdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iphdr);
    let mut dot11_hdr_offset: u8 = __qdf_nbuf_calc_80211_hdr_len(data);
    if ((((__qdf_nbuf_get_dot11_type(data)) as i32)) != ((8 as i32))) {
        return ((0 as i32)) != 0;
    }
    ipv4_offset = ((((((dot11_hdr_offset) as i32)).wrapping_add((8 as i32)))) as u8);
    iphdr = (((data).wrapping_offset((((ipv4_offset) as i32)) as isize)) as *mut iphdr);
    ipv4_hdr_len = ((((((iphdr::__bf_get_ihl(((iphdr) as *const iphdr))) as i32)).wrapping_mul((4 as i32)))) as u8);
    sport = (*(((((data).wrapping_offset((((ipv4_offset) as i32)) as isize)).wrapping_offset((((ipv4_hdr_len) as i32)) as isize)) as *mut u16)));
    dport = (*((((((data).wrapping_offset((((ipv4_offset) as i32)) as isize)).wrapping_offset((((ipv4_hdr_len) as i32)) as isize)).wrapping_offset(((2u64)) as isize)) as *mut u16)));
    if ((((((((sport) as i32)) == ((17152 as i32)))) && (((((dport) as i32)) == ((17408 as i32)))))) || (((((((sport) as i32)) == ((17408 as i32)))) && (((((dport) as i32)) == ((17152 as i32))))))) {
        return ((1 as i32)) != 0;
    } else {
        return ((0 as i32)) != 0;
    }
    false
}

// source line 2203
#[inline(always)]
unsafe extern "C" fn qdf_is_eapol_type(mut r#type: u16) -> bool {
    return ((((r#type) as i32)) == ((36488 as i32)));
}

// source line 2209
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_data_is_ipv4_eapol_pkt(mut data: *mut u8) -> bool {
    let mut ether_type: u16 = __qdf_nbuf_get_ether_type(data);
    return qdf_is_eapol_type(ether_type);
}

// source line 2219
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_dot11_data_is_ipv4_eapol_pkt(mut data: *mut u8) -> bool {
    let mut dot11_type: u16 = __qdf_nbuf_get_dot11_type(data);
    return qdf_is_eapol_type(dot11_type);
}

// source line 2230
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_is_ipv4_wapi_pkt(mut skb: *mut sk_buff) -> bool {
    let mut ether_type: u16 = (*(((((*(skb)).data).wrapping_offset(((12 as i32)) as isize)) as *mut u16)));
    if ((((ether_type) as i32)) == ((46216 as i32))) {
        return ((1 as i32)) != 0;
    } else {
        return ((0 as i32)) != 0;
    }
    false
}

// source line 2253
unsafe extern "C" fn qdf_nbuf_is_ipv6_vlan_pkt(mut data: *mut u8) -> bool {
    let mut ether_type: u16 = (*((((data).wrapping_offset(((12 as i32)) as isize)) as *mut u16)));
    if core::hint::unlikely(((((ether_type) as i32)) == ((129 as i32)))) {
        ether_type = (*((((data).wrapping_offset(((16 as i32)) as isize)) as *mut u16)));
        if ((((ether_type) as i32)) == ((56710 as i32))) {
            return ((1 as i32)) != 0;
        }
    }
    return ((0 as i32)) != 0;
}

// source line 2278
unsafe extern "C" fn qdf_nbuf_is_ipv4_vlan_pkt(mut data: *mut u8) -> bool {
    let mut ether_type: u16 = (*((((data).wrapping_offset(((12 as i32)) as isize)) as *mut u16)));
    if core::hint::unlikely(((((ether_type) as i32)) == ((129 as i32)))) {
        ether_type = (*((((data).wrapping_offset(((16 as i32)) as isize)) as *mut u16)));
        if ((((ether_type) as i32)) == ((8 as i32))) {
            return ((1 as i32)) != 0;
        }
    }
    return ((0 as i32)) != 0;
}

// source line 2294
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_data_is_ipv4_igmp_pkt(mut data: *mut u8) -> bool {
    let mut pkt_type: u8 = 0 as u8;
    '__lbl_is_igmp: {
        if __qdf_nbuf_data_is_ipv4_pkt(data) {
            pkt_type = (*((data).wrapping_offset(((23 as i32)) as isize)));
            break '__lbl_is_igmp;
        }
        if qdf_nbuf_is_ipv4_vlan_pkt(data) {
            pkt_type = (*((data).wrapping_offset(((27 as i32)) as isize)));
            break '__lbl_is_igmp;
        }
        return ((0 as i32)) != 0;
    } // label: is_igmp
    if ((((pkt_type) as i32)) == ((2 as i32))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
    false
}

// source line 2321
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_data_is_ipv6_igmp_pkt(mut data: *mut u8) -> bool {
    let mut pkt_type: u8 = 0 as u8;
    let mut next_hdr: u8 = 0 as u8;
    '__lbl_is_mld: {
        if __qdf_nbuf_data_is_ipv6_pkt(data) {
            pkt_type = (*((data).wrapping_offset(((20 as i32)) as isize)));
            next_hdr = (*(((data).wrapping_offset(((14 as i32)) as isize)).wrapping_offset(((40 as i32)) as isize)));
            break '__lbl_is_mld;
        }
        if qdf_nbuf_is_ipv6_vlan_pkt(data) {
            pkt_type = (*((data).wrapping_offset(((24 as i32)) as isize)));
            next_hdr = (*(((data).wrapping_offset(((18 as i32)) as isize)).wrapping_offset(((40 as i32)) as isize)));
            break '__lbl_is_mld;
        }
        return ((0 as i32)) != 0;
    } // label: is_mld
    if ((((pkt_type) as i32)) == ((58 as i32))) {
        return ((1 as i32)) != 0;
    }
    if ((((((pkt_type) as i32)) == ((0 as i32)))) && (((((next_hdr) as i32)) == ((58 as i32))))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
    false
}

// source line 2360
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_is_ipv4_igmp_leave_pkt(mut buf: *mut sk_buff) -> bool {
    let mut eh: *mut qdf_ether_header_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_ether_header_t);
    let mut ether_type: u16 = 0 as u16;
    let mut eth_hdr_size: u8 = (((14u64)) as u8);
    eh = ((qdf_nbuf_data(buf)) as *mut qdf_ether_header_t);
    ether_type = (*(eh)).ether_type;
    if ((((ether_type) as i32)) == ((((((((((129 as i32)) as u16)) as i32)) as u16)) as i32))) {
        let mut veth: *mut vlan_ethhdr = ((qdf_nbuf_data(buf)) as *mut vlan_ethhdr);
        ether_type = (*(veth)).h_vlan_encapsulated_proto;
        eth_hdr_size = (((18u64)) as u8);
    }
    if ((((ether_type) as i32)) == ((8 as i32))) {
        let mut iph: *mut iphdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iphdr);
        let mut ih: *mut igmphdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut igmphdr);
        iph = (((qdf_nbuf_data(buf)).wrapping_offset((((eth_hdr_size) as i32)) as isize)) as *mut iphdr);
        ih = (((((iph) as *mut u8)).wrapping_offset((((((iphdr::__bf_get_ihl(((iph) as *const iphdr))) as i32)).wrapping_mul((4 as i32)))) as isize)) as *mut igmphdr);
        match (((((*(ih)).r#type) as i32)) as i128) {
            23 => '__kf_sw_1: {
                return ((1 as i32)) != 0;
            },
            34 => '__kf_sw_1: {
                {
                    let mut ihv3: *mut igmpv3_report = ((ih) as *mut igmpv3_report);
                    let mut grec: *mut igmpv3_grec = (core::ptr::null_mut::<core::ffi::c_void>() as *mut igmpv3_grec);
                    let mut num: i32 = (0 as i32);
                    let mut i: i32 = (0 as i32);
                    let mut len: i32 = (0 as i32);
                    let mut r#type: i32 = (0 as i32);
                    num = ((((((__fswab16((*(ihv3)).ngrec)) as i32)) as u16)) as i32);
                    {
                        i = (0 as i32);
                        let mut __kf_first_2: bool = true;
                        '__kf_loop_2: loop {
                            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((i) < (num))) { break '__kf_loop_2; }
                            grec = ((((((((((&raw mut (*(ihv3)).grec)) as *mut igmpv3_grec)) as *mut u8)).wrapping_offset((len) as isize)) as *mut core::ffi::c_void)) as *mut igmpv3_grec);
                            r#type = (((*(grec)).grec_type) as i32);
                            if ((((r#type) == ((1 as i32)))) || (((r#type) == ((3 as i32))))) {
                                return ((1 as i32)) != 0;
                            }
                            { let __old = len; let __nv = __old.wrapping_add((((8u64)) as i32)); len = __nv; __nv };
                            { let __old = len; let __nv = __old.wrapping_add(((((((((__fswab16((*(grec)).grec_nsrcs)) as i32)) as u16)) as i32)).wrapping_mul((4 as i32)))); len = __nv; __nv };
                        }
                    }
                    break '__kf_sw_1;
                }
            },
            _ => '__kf_sw_1: {
                break '__kf_sw_1;
            },
        }
    }
    return ((0 as i32)) != 0;
}

// source line 2417
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_is_ipv6_igmp_leave_pkt(mut buf: *mut sk_buff) -> bool {
    let mut eh: *mut qdf_ether_header_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_ether_header_t);
    let mut ether_type: u16 = 0 as u16;
    let mut eth_hdr_size: u8 = (((14u64)) as u8);
    eh = ((qdf_nbuf_data(buf)) as *mut qdf_ether_header_t);
    ether_type = (*(eh)).ether_type;
    if ((((ether_type) as i32)) == ((((((((((129 as i32)) as u16)) as i32)) as u16)) as i32))) {
        let mut veth: *mut vlan_ethhdr = ((qdf_nbuf_data(buf)) as *mut vlan_ethhdr);
        ether_type = (*(veth)).h_vlan_encapsulated_proto;
        eth_hdr_size = (((18u64)) as u8);
    }
    if ((((ether_type) as i32)) == ((56710 as i32))) {
        let mut ip6h: *mut ipv6hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipv6hdr);
        let mut icmp6h: *mut icmp6hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut icmp6hdr);
        let mut nexthdr: u8 = 0 as u8;
        let mut frag_off: u16 = (0 as u16);
        let mut offset: i32 = 0 as i32;
        let mut buf_copy: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
        ip6h = (((qdf_nbuf_data(buf)).wrapping_offset((((eth_hdr_size) as i32)) as isize)) as *mut ipv6hdr);
        if (((((((*(ip6h)).nexthdr) as i32)) != ((0 as i32)))) || ((((((*(ip6h)).payload_len) as i32)) == ((0 as i32))))) {
            return ((0 as i32)) != 0;
        }
        buf_copy = qdf_nbuf_copy(buf);
        if core::hint::likely((!(!(buf_copy).is_null()))) {
            return ((0 as i32)) != 0;
        }
        nexthdr = (*(ip6h)).nexthdr;
        offset = ipv6_skip_exthdr(((buf_copy) as *const sk_buff), ((((((eth_hdr_size) as u64)).wrapping_add((40u64)))) as i32), (((&raw mut (nexthdr))) as *mut u8), (((&raw mut (frag_off))) as *mut u16));
        qdf_nbuf_free(buf_copy);
        if ((((offset) < ((0 as i32)))) || (((((nexthdr) as i32)) != ((58 as i32))))) {
            return ((0 as i32)) != 0;
        }
        icmp6h = (((qdf_nbuf_data(buf)).wrapping_offset((offset) as isize)) as *mut icmp6hdr);
        match (((((*(icmp6h)).icmp6_type) as i32)) as i128) {
            132 => '__kf_sw_1: {
                return ((1 as i32)) != 0;
            },
            143 => '__kf_sw_1: {
                {
                    let mut mh: *mut mld2_report = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mld2_report);
                    let mut grec: *mut mld2_grec = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mld2_grec);
                    let mut num: i32 = (0 as i32);
                    let mut i: i32 = (0 as i32);
                    let mut len: i32 = (0 as i32);
                    let mut r#type: i32 = ((1 as i32)).wrapping_neg();
                    mh = ((icmp6h) as *mut mld2_report);
                    num = ((((((__fswab16((*((((&raw mut (((*(mh)).mld2r_hdr).icmp6_dataun).un_data16)) as *mut u16)).wrapping_offset(((1 as i32)) as isize)))) as i32)) as u16)) as i32);
                    {
                        i = (0 as i32);
                        let mut __kf_first_2: bool = true;
                        '__kf_loop_2: loop {
                            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((i) < (num))) { break '__kf_loop_2; }
                            grec = ((((((((((&raw mut (*(mh)).mld2r_grec)) as *mut mld2_grec)) as *mut u8)).wrapping_offset((len) as isize)) as *mut core::ffi::c_void)) as *mut mld2_grec);
                            r#type = (((*(grec)).grec_type) as i32);
                            if ((((r#type) == ((1 as i32)))) || (((r#type) == ((3 as i32))))) {
                                return ((1 as i32)) != 0;
                            } else {
                                if ((r#type) == ((6 as i32))) {
                                    return ((1 as i32)) != 0;
                                }
                            }
                            { let __old = len; let __nv = __old.wrapping_add((((20u64)) as i32)); len = __nv; __nv };
                            { let __old = len; let __nv = __old.wrapping_add(((((((((((__fswab16((*(grec)).grec_nsrcs)) as i32)) as u16)) as u64)).wrapping_mul((16u64)))) as i32)); len = __nv; __nv };
                        }
                    }
                    break '__kf_sw_1;
                }
            },
            _ => '__kf_sw_1: {
                break '__kf_sw_1;
            },
        }
    }
    return ((0 as i32)) != 0;
}

// source line 2501
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_is_ipv4_tdls_pkt(mut skb: *mut sk_buff) -> bool {
    let mut ether_type: u16 = (*(((((*(skb)).data).wrapping_offset(((12 as i32)) as isize)) as *mut u16)));
    if ((((ether_type) as i32)) == ((3465 as i32))) {
        return ((1 as i32)) != 0;
    } else {
        return ((0 as i32)) != 0;
    }
    false
}

// source line 2515
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_data_is_ipv4_arp_pkt(mut data: *mut u8) -> bool {
    let mut ether_type: u16 = __qdf_nbuf_get_ether_type(data);
    if ((((ether_type) as i32)) == ((1544 as i32))) {
        return ((1 as i32)) != 0;
    } else {
        return ((0 as i32)) != 0;
    }
    false
}

// source line 2528
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_dot11_data_is_ipv4_arp_pkt(mut data: *mut u8) -> bool {
    let mut dot11_type: u16 = __qdf_nbuf_get_dot11_type(data);
    if ((((dot11_type) as i32)) == ((1544 as i32))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 2542
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_data_is_arp_req(mut data: *mut u8) -> bool {
    let mut op_code: u16 = (*((((data).wrapping_offset(((20 as i32)) as isize)) as *mut u16)));
    if ((((op_code) as i32)) == ((256 as i32))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 2554
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_data_is_arp_rsp(mut data: *mut u8) -> bool {
    let mut op_code: u16 = (*((((data).wrapping_offset(((20 as i32)) as isize)) as *mut u16)));
    if ((((op_code) as i32)) == ((512 as i32))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 2566
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_get_arp_src_ip(mut data: *mut u8) -> u32 {
    let mut src_ip: u32 = (*((((data).wrapping_offset(((28 as i32)) as isize)) as *mut u32)));
    return src_ip;
}

// source line 2576
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_get_arp_tgt_ip(mut data: *mut u8) -> u32 {
    let mut tgt_ip: u32 = (*((((data).wrapping_offset(((38 as i32)) as isize)) as *mut u32)));
    return tgt_ip;
}

// source line 2586
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_get_dns_domain_name(mut data: *mut u8, mut len: u32) -> *mut u8 {
    let mut domain_name: *mut u8 = (data).wrapping_offset(((54 as i32)) as isize);
    return domain_name;
}

// source line 2595
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_data_is_dns_query(mut data: *mut u8) -> bool {
    let mut op_code: u16 = 0 as u16;
    let mut tgt_port: u16 = (*((((data).wrapping_offset(((36 as i32)) as isize)) as *mut u16)));
    if ((((tgt_port) as i32)) == ((13568 as i32))) {
        op_code = (*((((data).wrapping_offset(((44 as i32)) as isize)) as *mut u16)));
        if ((((((((((((op_code) as i32)) << (((8 as i32)) as u32))) & ((65280 as i32)))) | (((((((op_code) as i32)) >> (((8 as i32)) as u32))) & ((255 as i32)))))) & ((63488 as i32)))) == ((0 as i32))) {
            return ((1 as i32)) != 0;
        }
    }
    return ((0 as i32)) != 0;
}

// source line 2615
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_dot11_data_is_dns_query(mut data: *mut u8) -> bool {
    let mut op_code: u16 = 0 as u16;
    let mut tgt_port: u16 = 0 as u16;
    let mut dot11_hdr_offset: u8 = __qdf_nbuf_calc_80211_hdr_len(data);
    tgt_port = (*(((((data).wrapping_offset((((dot11_hdr_offset) as i32)) as isize)).wrapping_offset(((30 as i32)) as isize)) as *mut u16)));
    if ((((tgt_port) as i32)) == ((13568 as i32))) {
        op_code = (*(((((data).wrapping_offset((((dot11_hdr_offset) as i32)) as isize)).wrapping_offset(((38 as i32)) as isize)) as *mut u16)));
        if ((((((((((((op_code) as i32)) << (((8 as i32)) as u32))) & ((65280 as i32)))) | (((((((op_code) as i32)) >> (((8 as i32)) as u32))) & ((255 as i32)))))) & ((63488 as i32)))) == ((0 as i32))) {
            return ((1 as i32)) != 0;
        }
    }
    return ((0 as i32)) != 0;
}

// source line 2640
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_data_is_dns_response(mut data: *mut u8) -> bool {
    let mut op_code: u16 = 0 as u16;
    let mut src_port: u16 = (*((((data).wrapping_offset(((34 as i32)) as isize)) as *mut u16)));
    if ((((src_port) as i32)) == ((13568 as i32))) {
        op_code = (*((((data).wrapping_offset(((44 as i32)) as isize)) as *mut u16)));
        if ((((((((((((op_code) as i32)) << (((8 as i32)) as u32))) & ((65280 as i32)))) | (((((((op_code) as i32)) >> (((8 as i32)) as u32))) & ((255 as i32)))))) & ((63488 as i32)))) == ((32768 as i32))) {
            return ((1 as i32)) != 0;
        }
    }
    return ((0 as i32)) != 0;
}

// source line 2661
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_dot11_data_is_dns_response(mut data: *mut u8) -> bool {
    let mut op_code: u16 = 0 as u16;
    let mut src_port: u16 = 0 as u16;
    let mut dot11_hdr_offset: u8 = __qdf_nbuf_calc_80211_hdr_len(data);
    src_port = (*(((((data).wrapping_offset((((dot11_hdr_offset) as i32)) as isize)).wrapping_offset(((28 as i32)) as isize)) as *mut u16)));
    if ((((src_port) as i32)) == ((13568 as i32))) {
        op_code = (*(((((data).wrapping_offset((((dot11_hdr_offset) as i32)) as isize)).wrapping_offset(((38 as i32)) as isize)) as *mut u16)));
        if ((((((((((((op_code) as i32)) << (((8 as i32)) as u32))) & ((65280 as i32)))) | (((((((op_code) as i32)) >> (((8 as i32)) as u32))) & ((255 as i32)))))) & ((63488 as i32)))) == ((32768 as i32))) {
            return ((1 as i32)) != 0;
        }
    }
    return ((0 as i32)) != 0;
}

// source line 2686
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_data_is_tcp_fin(mut data: *mut u8) -> bool {
    let mut op_code: u8 = (*((data).wrapping_offset(((47 as i32)) as isize)));
    if ((((op_code) as i32)) == ((1 as i32))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 2699
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_dot11_data_is_tcp_fin(mut data: *mut u8) -> bool {
    let mut op_code: u8 = 0 as u8;
    let mut dot11_hdr_offset: u8 = __qdf_nbuf_calc_80211_hdr_len(data);
    op_code = (*(((data).wrapping_offset((((dot11_hdr_offset) as i32)) as isize)).wrapping_offset(((41 as i32)) as isize)));
    if ((((op_code) as i32)) == ((1 as i32))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 2714
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_data_is_tcp_fin_ack(mut data: *mut u8) -> bool {
    let mut op_code: u8 = (*((data).wrapping_offset(((47 as i32)) as isize)));
    if ((((op_code) as i32)) == ((17 as i32))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 2727
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_dot11_data_is_tcp_fin_ack(mut data: *mut u8) -> bool {
    let mut op_code: u8 = 0 as u8;
    let mut dot11_hdr_offset: u8 = __qdf_nbuf_calc_80211_hdr_len(data);
    op_code = (*(((data).wrapping_offset((((dot11_hdr_offset) as i32)) as isize)).wrapping_offset(((41 as i32)) as isize)));
    if ((((op_code) as i32)) == ((17 as i32))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 2742
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_data_is_tcp_syn(mut data: *mut u8) -> bool {
    let mut op_code: u8 = (*((data).wrapping_offset(((47 as i32)) as isize)));
    if ((((op_code) as i32)) == ((2 as i32))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 2754
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_dot11_data_is_tcp_syn(mut data: *mut u8) -> bool {
    let mut op_code: u8 = 0 as u8;
    let mut dot11_hdr_offset: u8 = __qdf_nbuf_calc_80211_hdr_len(data);
    op_code = (*(((data).wrapping_offset((((dot11_hdr_offset) as i32)) as isize)).wrapping_offset(((41 as i32)) as isize)));
    if ((((op_code) as i32)) == ((2 as i32))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 2768
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_data_is_tcp_syn_ack(mut data: *mut u8) -> bool {
    let mut op_code: u8 = (*((data).wrapping_offset(((47 as i32)) as isize)));
    if ((((op_code) as i32)) == ((18 as i32))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 2780
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_dot11_data_is_tcp_syn_ack(mut data: *mut u8) -> bool {
    let mut op_code: u8 = 0 as u8;
    let mut dot11_hdr_offset: u8 = __qdf_nbuf_calc_80211_hdr_len(data);
    op_code = (*(((data).wrapping_offset((((dot11_hdr_offset) as i32)) as isize)).wrapping_offset(((41 as i32)) as isize)));
    if ((((op_code) as i32)) == ((18 as i32))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 2794
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_data_is_tcp_rst(mut data: *mut u8) -> bool {
    let mut op_code: u8 = (*((data).wrapping_offset(((47 as i32)) as isize)));
    if ((((op_code) as i32)) == ((4 as i32))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 2807
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_dot11_data_is_tcp_rst(mut data: *mut u8) -> bool {
    let mut op_code: u8 = 0 as u8;
    let mut dot11_hdr_offset: u8 = __qdf_nbuf_calc_80211_hdr_len(data);
    op_code = (*(((data).wrapping_offset((((dot11_hdr_offset) as i32)) as isize)).wrapping_offset(((41 as i32)) as isize)));
    if ((((op_code) as i32)) == ((4 as i32))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 2822
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_data_is_tcp_ack(mut data: *mut u8) -> bool {
    let mut op_code: u8 = (*((data).wrapping_offset(((47 as i32)) as isize)));
    if ((((op_code) as i32)) == ((16 as i32))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 2834
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_dot11_data_is_tcp_ack(mut data: *mut u8) -> bool {
    let mut op_code: u8 = 0 as u8;
    let mut dot11_hdr_offset: u8 = __qdf_nbuf_calc_80211_hdr_len(data);
    op_code = (*(((data).wrapping_offset((((dot11_hdr_offset) as i32)) as isize)).wrapping_offset(((41 as i32)) as isize)));
    if ((((op_code) as i32)) == ((16 as i32))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 2848
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_data_get_tcp_src_port(mut data: *mut u8) -> u16 {
    let mut src_port: u16 = (*((((data).wrapping_offset(((34 as i32)) as isize)) as *mut u16)));
    return src_port;
}

// source line 2858
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_data_get_tcp_dst_port(mut data: *mut u8) -> u16 {
    let mut tgt_port: u16 = (*((((data).wrapping_offset(((36 as i32)) as isize)) as *mut u16)));
    return tgt_port;
}

// source line 2868
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_data_is_icmpv4_req(mut data: *mut u8) -> bool {
    let mut op_code: u8 = (*((data).wrapping_offset(((34 as i32)) as isize)));
    if ((((op_code) as i32)) == ((8 as i32))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 2882
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_data_is_icmpv4_rsp(mut data: *mut u8) -> bool {
    let mut op_code: u8 = (*((data).wrapping_offset(((34 as i32)) as isize)));
    if ((((op_code) as i32)) == ((0 as i32))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 2896
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_data_is_icmpv4_redirect(mut data: *mut u8) -> bool {
    let mut op_code: u8 = (*((data).wrapping_offset(((34 as i32)) as isize)));
    if ((((op_code) as i32)) == ((5 as i32))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 2910
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_data_is_icmpv6_redirect(mut data: *mut u8) -> bool {
    let mut subtype: u8 = (*((data).wrapping_offset(((54 as i32)) as isize)));
    if ((((subtype) as i32)) == ((137 as i32))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 2923
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_get_icmpv4_src_ip(mut data: *mut u8) -> u32 {
    let mut src_ip: u32 = (*((((data).wrapping_offset(((26 as i32)) as isize)) as *mut u32)));
    return src_ip;
}

// source line 2933
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_get_icmpv4_tgt_ip(mut data: *mut u8) -> u32 {
    let mut tgt_ip: u32 = (*((((data).wrapping_offset(((30 as i32)) as isize)) as *mut u32)));
    return tgt_ip;
}

// source line 2943
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_data_is_ipv6_pkt(mut data: *mut u8) -> bool {
    let mut ether_type: u16 = (*((((data).wrapping_offset(((12 as i32)) as isize)) as *mut u16)));
    if ((((ether_type) as i32)) == ((56710 as i32))) {
        return ((1 as i32)) != 0;
    } else {
        return ((0 as i32)) != 0;
    }
    false
}

// source line 2957
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_dot11_data_is_ipv6_pkt(mut data: *mut u8) -> bool {
    let mut dot11_type: u16 = __qdf_nbuf_get_dot11_type(data);
    if ((((dot11_type) as i32)) == ((56710 as i32))) {
        return ((1 as i32)) != 0;
    } else {
        return ((0 as i32)) != 0;
    }
    false
}

// source line 2971
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_data_is_ipv6_dhcp_pkt(mut data: *mut u8) -> bool {
    let mut sport: u16 = 0 as u16;
    let mut dport: u16 = 0 as u16;
    let mut ipv6_offset: u8 = 0 as u8;
    if (!(__qdf_nbuf_data_is_ipv6_pkt(data))) {
        return ((0 as i32)) != 0;
    }
    ipv6_offset = __qdf_nbuf_get_ip_offset(data);
    sport = (*(((((data).wrapping_offset((((ipv6_offset) as i32)) as isize)).wrapping_offset(((40 as i32)) as isize)) as *mut u16)));
    dport = (*((((((data).wrapping_offset((((ipv6_offset) as i32)) as isize)).wrapping_offset(((40 as i32)) as isize)).wrapping_offset(((2u64)) as isize)) as *mut u16)));
    if ((((((((sport) as i32)) == ((8962 as i32)))) && (((((dport) as i32)) == ((8706 as i32)))))) || (((((((sport) as i32)) == ((8706 as i32)))) && (((((dport) as i32)) == ((8962 as i32))))))) {
        return ((1 as i32)) != 0;
    } else {
        return ((0 as i32)) != 0;
    }
    false
}

// source line 2997
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_dot11_data_is_ipv6_dhcp_pkt(mut data: *mut u8) -> bool {
    let mut sport: u16 = 0 as u16;
    let mut dport: u16 = 0 as u16;
    let mut ipv6_offset: u8 = 0 as u8;
    let mut dot11_hdr_offset: u8 = __qdf_nbuf_calc_80211_hdr_len(data);
    if (!(__qdf_nbuf_dot11_data_is_ipv6_pkt(data))) {
        return ((0 as i32)) != 0;
    }
    ipv6_offset = (((8 as i32)) as u8);
    sport = (*((((((data).wrapping_offset((((dot11_hdr_offset) as i32)) as isize)).wrapping_offset((((ipv6_offset) as i32)) as isize)).wrapping_offset(((40 as i32)) as isize)) as *mut u16)));
    dport = (*(((((((data).wrapping_offset((((dot11_hdr_offset) as i32)) as isize)).wrapping_offset((((ipv6_offset) as i32)) as isize)).wrapping_offset(((40 as i32)) as isize)).wrapping_offset(((2u64)) as isize)) as *mut u16)));
    if ((((((((sport) as i32)) == ((8962 as i32)))) && (((((dport) as i32)) == ((8706 as i32)))))) || (((((((sport) as i32)) == ((8706 as i32)))) && (((((dport) as i32)) == ((8962 as i32))))))) {
        return ((1 as i32)) != 0;
    } else {
        return ((0 as i32)) != 0;
    }
    false
}

// source line 3026
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_data_is_ipv6_mdns_pkt(mut data: *mut u8) -> bool {
    let mut sport: u16 = 0 as u16;
    let mut dport: u16 = 0 as u16;
    sport = (*(((((data).wrapping_offset(((14 as i32)) as isize)).wrapping_offset(((40 as i32)) as isize)) as *mut u16)));
    dport = (*((((((data).wrapping_offset(((14 as i32)) as isize)).wrapping_offset(((40 as i32)) as isize)).wrapping_offset(((2u64)) as isize)) as *mut u16)));
    if ((((((sport) as i32)) == ((59668 as i32)))) && (((((dport) as i32)) == (((sport) as i32))))) {
        return ((1 as i32)) != 0;
    } else {
        return ((0 as i32)) != 0;
    }
    false
}

// source line 3046
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_data_is_ipv4_mcast_pkt(mut data: *mut u8) -> bool {
    if __qdf_nbuf_data_is_ipv4_pkt(data) {
        let mut dst_addr: *mut u32 = (((data).wrapping_offset(((30 as i32)) as isize)) as *mut u32);
        if (((((*(dst_addr))) & ((240 as u32)))) == ((224 as u32))) {
            return ((1 as i32)) != 0;
        } else {
            return ((0 as i32)) != 0;
        }
    } else {
        return ((0 as i32)) != 0;
    }
    false
}

// source line 3066
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_data_is_ipv6_mcast_pkt(mut data: *mut u8) -> bool {
    if __qdf_nbuf_data_is_ipv6_pkt(data) {
        let mut dst_addr: *mut u16 = (((data).wrapping_offset(((38 as i32)) as isize)) as *mut u16);
        if (((((((*(dst_addr))) as i32)) & ((255 as i32)))) == ((255 as i32))) {
            return ((1 as i32)) != 0;
        } else {
            return ((0 as i32)) != 0;
        }
    } else {
        return ((0 as i32)) != 0;
    }
    false
}

// source line 3087
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_data_is_icmp_pkt(mut data: *mut u8) -> bool {
    if __qdf_nbuf_data_is_ipv4_pkt(data) {
        let mut pkt_type: u8 = (*((data).wrapping_offset(((23 as i32)) as isize)));
        if ((((pkt_type) as i32)) == ((1 as i32))) {
            return ((1 as i32)) != 0;
        } else {
            return ((0 as i32)) != 0;
        }
    } else {
        return ((0 as i32)) != 0;
    }
    false
}

// source line 3105
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_dot11_data_is_icmp_pkt(mut data: *mut u8) -> bool {
    if __qdf_nbuf_dot11_data_is_ipv4_pkt(data) {
        let mut pkt_type: u8 = 0 as u8;
        let mut dot11_hdr_offset: u8 = __qdf_nbuf_calc_80211_hdr_len(data);
        pkt_type = (*(((data).wrapping_offset((((dot11_hdr_offset) as i32)) as isize)).wrapping_offset(((17 as i32)) as isize)));
        if ((((pkt_type) as i32)) == ((1 as i32))) {
            return ((1 as i32)) != 0;
        } else {
            return ((0 as i32)) != 0;
        }
    } else {
        return ((0 as i32)) != 0;
    }
    false
}

// source line 3126
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_data_is_icmpv6_pkt(mut data: *mut u8) -> bool {
    if __qdf_nbuf_data_is_ipv6_pkt(data) {
        let mut pkt_type: u8 = (*((data).wrapping_offset(((20 as i32)) as isize)));
        if ((((pkt_type) as i32)) == ((58 as i32))) {
            return ((1 as i32)) != 0;
        } else {
            return ((0 as i32)) != 0;
        }
    } else {
        return ((0 as i32)) != 0;
    }
    false
}

// source line 3144
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_dot11_data_is_icmpv6_pkt(mut data: *mut u8) -> bool {
    if __qdf_nbuf_dot11_data_is_ipv6_pkt(data) {
        let mut pkt_type: u8 = 0 as u8;
        let mut dot11_hdr_offset: u8 = __qdf_nbuf_calc_80211_hdr_len(data);
        pkt_type = (*(((data).wrapping_offset((((dot11_hdr_offset) as i32)) as isize)).wrapping_offset(((14 as i32)) as isize)));
        if ((((pkt_type) as i32)) == ((58 as i32))) {
            return ((1 as i32)) != 0;
        } else {
            return ((0 as i32)) != 0;
        }
    } else {
        return ((0 as i32)) != 0;
    }
    false
}

// source line 3165
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_data_is_ipv4_udp_pkt(mut data: *mut u8) -> bool {
    if __qdf_nbuf_data_is_ipv4_pkt(data) {
        let mut pkt_type: u8 = (*((data).wrapping_offset(((23 as i32)) as isize)));
        if ((((pkt_type) as i32)) == ((17 as i32))) {
            return ((1 as i32)) != 0;
        } else {
            return ((0 as i32)) != 0;
        }
    } else {
        return ((0 as i32)) != 0;
    }
    false
}

// source line 3181
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_data_is_ipv4_tcp_pkt(mut data: *mut u8) -> bool {
    if __qdf_nbuf_data_is_ipv4_pkt(data) {
        let mut pkt_type: u8 = (*((data).wrapping_offset(((23 as i32)) as isize)));
        if ((((pkt_type) as i32)) == ((6 as i32))) {
            return ((1 as i32)) != 0;
        } else {
            return ((0 as i32)) != 0;
        }
    } else {
        return ((0 as i32)) != 0;
    }
    false
}

// source line 3197
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_dot11_data_is_ipv4_tcp_pkt(mut data: *mut u8) -> bool {
    if __qdf_nbuf_dot11_data_is_ipv4_pkt(data) {
        let mut pkt_type: u8 = 0 as u8;
        let mut dot11_hdr_offset: u8 = __qdf_nbuf_calc_80211_hdr_len(data);
        pkt_type = (*(((data).wrapping_offset((((dot11_hdr_offset) as i32)) as isize)).wrapping_offset(((17 as i32)) as isize)));
        if ((((pkt_type) as i32)) == ((6 as i32))) {
            return ((1 as i32)) != 0;
        } else {
            return ((0 as i32)) != 0;
        }
    } else {
        return ((0 as i32)) != 0;
    }
    false
}

// source line 3216
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_data_is_ipv6_udp_pkt(mut data: *mut u8) -> bool {
    if __qdf_nbuf_data_is_ipv6_pkt(data) {
        let mut pkt_type: u8 = (*((data).wrapping_offset(((20 as i32)) as isize)));
        if ((((pkt_type) as i32)) == ((17 as i32))) {
            return ((1 as i32)) != 0;
        } else {
            return ((0 as i32)) != 0;
        }
    } else {
        return ((0 as i32)) != 0;
    }
    false
}

// source line 3232
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_data_is_ipv6_tcp_pkt(mut data: *mut u8) -> bool {
    if __qdf_nbuf_data_is_ipv6_pkt(data) {
        let mut pkt_type: u8 = (*((data).wrapping_offset(((20 as i32)) as isize)));
        if ((((pkt_type) as i32)) == ((6 as i32))) {
            return ((1 as i32)) != 0;
        } else {
            return ((0 as i32)) != 0;
        }
    } else {
        return ((0 as i32)) != 0;
    }
    false
}

// source line 3248
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_dot11_data_is_ipv6_tcp_pkt(mut data: *mut u8) -> bool {
    if __qdf_nbuf_dot11_data_is_ipv6_pkt(data) {
        let mut pkt_type: u8 = 0 as u8;
        let mut dot11_hdr_offset: u8 = __qdf_nbuf_calc_80211_hdr_len(data);
        pkt_type = (*(((data).wrapping_offset((((dot11_hdr_offset) as i32)) as isize)).wrapping_offset(((14 as i32)) as isize)));
        if ((((pkt_type) as i32)) == ((6 as i32))) {
            return ((1 as i32)) != 0;
        } else {
            return ((0 as i32)) != 0;
        }
    } else {
        return ((0 as i32)) != 0;
    }
    false
}

// source line 3267
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_is_bcast_pkt(mut nbuf: *mut sk_buff) -> bool {
    let mut eh: *mut ethhdr = ((qdf_nbuf_data(nbuf)) as *mut ethhdr);
    return qdf_is_macaddr_broadcast((((((((&raw mut (*(eh)).h_dest)) as *mut u8)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
}

// source line 3274
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_is_mcast_replay(mut nbuf: *mut sk_buff) -> bool {
    let mut skb: *mut sk_buff = nbuf;
    let mut eth: *mut ethhdr = eth_hdr(((skb) as *const sk_buff));
    if core::hint::likely(((((sk_buff::__bf_get_pkt_type(((skb) as *const sk_buff))) as i32)) != ((2 as i32)))) {
        return ((0 as i32)) != 0;
    }
    if core::hint::unlikely(ether_addr_equal((((((&raw mut (*(eth)).h_source)) as *mut u8)) as *const u8), (*((*(skb)).dev)).dev_addr)) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 3288
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_is_arp_local(mut skb: *mut sk_buff, mut local_ip: *mut u8) -> bool {
    let mut arp: *mut arphdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut arphdr);
    let mut arp_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    arp = (((*(skb)).data) as *mut arphdr);
    if (((((((*(arp)).ar_op) as i32)) == ((((((((((256 as i32)) as u16)) as i32)) as u16)) as i32)))) && (!(local_ip).is_null())) {
        arp_ptr = (((arp).wrapping_offset(((1 as i32)) as isize)) as *mut u8);
        { let __old = arp_ptr; let __nv = __old.wrapping_offset(((16 as i32)) as isize); arp_ptr = __nv; __nv };
        __qdf_trace_noop((((56 as i32)) as u32), ((b"ARP packet: local IP: %d.%d.%d.%d dest IP:%d.%d.%d.%d\0".as_ptr()) as *const u8), (((*(local_ip).wrapping_offset(((0 as i32)) as isize))) as i32), (((*(local_ip).wrapping_offset(((1 as i32)) as isize))) as i32), (((*(local_ip).wrapping_offset(((2 as i32)) as isize))) as i32), (((*(local_ip).wrapping_offset(((3 as i32)) as isize))) as i32), (((*(arp_ptr).wrapping_offset(((0 as i32)) as isize))) as i32), (((*(arp_ptr).wrapping_offset(((1 as i32)) as isize))) as i32), (((*(arp_ptr).wrapping_offset(((2 as i32)) as isize))) as i32), (((*(arp_ptr).wrapping_offset(((3 as i32)) as isize))) as i32));
        if (qdf_mem_cmp(((arp_ptr) as *const core::ffi::c_void), ((local_ip) as *const core::ffi::c_void), (((4 as i32)) as u64))) != 0 {
            return ((0 as i32)) != 0;
        } else {
            return ((1 as i32)) != 0;
        }
    }
    return ((0 as i32)) != 0;
}

// source line 3320
#[inline(always)]
unsafe extern "C" fn __qdf_nbuf_data_get_tcp_hdr_len(mut data: *mut u8, mut tcp_hdr_len_offset: u8) -> u8 {
    let mut tcp_hdr_len: u8 = (*((data).wrapping_offset((((tcp_hdr_len_offset) as i32)) as isize)));
    tcp_hdr_len = ((((((((((tcp_hdr_len) as i32)) & ((240 as i32)))) >> (((4 as i32)) as u32))).wrapping_mul((4 as i32)))) as u8);
    return tcp_hdr_len;
}

// source line 3335
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_is_ipv4_v6_pure_tcp_ack(mut skb: *mut sk_buff) -> bool {
    let mut is_tcp_ack: bool = ((0 as i32)) != 0;
    let mut op_code: u8 = 0 as u8;
    let mut tcp_hdr_len: u8 = 0 as u8;
    let mut ip_payload_len: u16 = 0 as u16;
    let mut data: *mut u8 = (*(skb)).data;
    if ((((qdf_nbuf_len(skb)) > ((((100 as i32)) as u64)))) || ((((qdf_nbuf_is_nonlinear(skb)) as i32)) != 0)) {
        return ((0 as i32)) != 0;
    }
    if qdf_nbuf_is_ipv4_tcp_pkt(skb) {
        ip_payload_len = (((((((((((((*((((data).wrapping_offset(((16 as i32)) as isize)) as *mut u16)))) as i32)) << (((8 as i32)) as u32))) & ((65280 as i32)))) | ((((((((*((((data).wrapping_offset(((16 as i32)) as isize)) as *mut u16)))) as i32)) >> (((8 as i32)) as u32))) & ((255 as i32)))))).wrapping_sub((20 as i32)))) as u16);
        tcp_hdr_len = __qdf_nbuf_data_get_tcp_hdr_len(data, (((46 as i32)) as u8));
        op_code = (*((data).wrapping_offset(((47 as i32)) as isize)));
        if ((((((ip_payload_len) as i32)) == (((tcp_hdr_len) as i32)))) && (((((op_code) as i32)) == ((16 as i32))))) {
            is_tcp_ack = ((1 as i32)) != 0;
        }
    } else {
        if qdf_nbuf_is_ipv6_tcp_pkt(skb) {
            ip_payload_len = (((((((((((*((((data).wrapping_offset(((18 as i32)) as isize)) as *mut u16)))) as i32)) << (((8 as i32)) as u32))) & ((65280 as i32)))) | ((((((((*((((data).wrapping_offset(((18 as i32)) as isize)) as *mut u16)))) as i32)) >> (((8 as i32)) as u32))) & ((255 as i32)))))) as u16);
            tcp_hdr_len = __qdf_nbuf_data_get_tcp_hdr_len(data, (((66 as i32)) as u8));
            op_code = (*((data).wrapping_offset(((67 as i32)) as isize)));
            if ((((((ip_payload_len) as i32)) == (((tcp_hdr_len) as i32)))) && (((((op_code) as i32)) == ((16 as i32))))) {
                is_tcp_ack = ((1 as i32)) != 0;
            }
        }
    }
    return is_tcp_ack;
}

// source line 3401
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_nbuf_fast_xmit(mut nbuf: *mut sk_buff) -> bool {
    return ((0 as i32)) != 0;
}

// source line 3408
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_nbuf_set_fast_xmit(mut nbuf: *mut sk_buff, mut value: i32) {
}

// source line 4623
unsafe extern "C" fn qdf_nbuf_adj_tso_frag(mut skb: *mut sk_buff) -> u8 {
    let mut eit_hdr_len: u32 = 0 as u32;
    let mut eit_hdr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut byte_8_align_offset: u8 = 0 as u8;
    eit_hdr = (*(skb)).data;
    eit_hdr_len = ((((((((((skb_transport_header(((skb) as *const sk_buff))) as usize as isize).wrapping_sub((skb_mac_header(((skb) as *const sk_buff))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)).wrapping_add(((tcp_hdrlen(((skb) as *const sk_buff))) as i64)))) as u32);
    byte_8_align_offset = ((((((((eit_hdr) as u64)).wrapping_add(((eit_hdr_len) as u64)))) & ((((7 as i64)) as u64)))) as u8);
    if core::hint::unlikely((byte_8_align_offset) != 0) {
        if core::hint::unlikely(((skb_headroom(((skb) as *const sk_buff))) < (((byte_8_align_offset) as u32)))) {
            return (0 as u8);
        }
        qdf_nbuf_push_head(skb, ((byte_8_align_offset) as u64));
        qdf_mem_move((((*(skb)).data) as *mut core::ffi::c_void), ((((*(skb)).data).wrapping_offset((((byte_8_align_offset) as i32)) as isize)) as *const core::ffi::c_void), eit_hdr_len);
        { let __lp = ((&raw mut (*(skb)).len)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_sub(((byte_8_align_offset) as u32)); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(skb)).mac_header)) as *mut u16; let __old = *__lp; let __nv = __old.wrapping_sub(((((byte_8_align_offset) as i32)) as u16)); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(skb)).network_header)) as *mut u16; let __old = *__lp; let __nv = __old.wrapping_sub(((((byte_8_align_offset) as i32)) as u16)); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(skb)).transport_header)) as *mut u16; let __old = *__lp; let __nv = __old.wrapping_sub(((((byte_8_align_offset) as i32)) as u16)); *__lp = __nv; __nv };
    }
    return byte_8_align_offset;
}

// source line 4661
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_record_nbuf_nbytes(mut nbytes: u32, mut dir: u32, mut is_mapped: bool) {
    __qdf_record_nbuf_nbytes(((nbytes) as i32), dir, is_mapped);
}

// source line 4683
#[inline(always)]
unsafe extern "C" fn qdf_nbuf_tso_map_frag(mut osdev: *mut __qdf_device, mut tso_frag_vaddr: *mut core::ffi::c_void, mut nbytes: u32, mut dir: u32) -> u64 {
    let mut tso_frag_paddr: u64 = (0 as u64);
    tso_frag_paddr = dma_map_single_attrs((*(osdev)).dev, tso_frag_vaddr, ((nbytes) as u64), __qdf_dma_dir_to_os(dir), (0 as u64));
    if core::hint::unlikely((dma_mapping_error((*(osdev)).dev, tso_frag_paddr)) != 0) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DMA mapping error!\0".as_ptr()) as *const u8), ((b"qdf_nbuf_tso_map_frag\0".as_ptr()) as *const u8));
        {
            {
                { {
}
_printk(((b"\x013Assertion failed! %s:%s %s:%d\n\0".as_ptr()) as *const u8), ((b"0\0".as_ptr()) as *mut u8), ((b"qdf_nbuf_tso_map_frag\0".as_ptr()) as *const u8), ((b"cmn/qdf/linux/src/qdf_nbuf.c\0".as_ptr()) as *mut u8), (4693 as i32)) };
                dump_stack();
                {
                    {
                    }
                }
            }
        }
        return (0 as u64);
    }
    qdf_record_nbuf_nbytes(nbytes, dir, ((1 as i32)) != 0);
    return tso_frag_paddr;
}

// source line 4711
#[inline(always)]
unsafe extern "C" fn qdf_nbuf_tso_unmap_frag(mut osdev: *mut __qdf_device, mut tso_frag_paddr: u64, mut nbytes: u32, mut dir: u32) {
    qdf_record_nbuf_nbytes(nbytes, dir, ((0 as i32)) != 0);
    dma_unmap_single_attrs((*(osdev)).dev, tso_frag_paddr, ((nbytes) as u64), __qdf_dma_dir_to_os(dir), (0 as u64));
}

// source line 4732
unsafe extern "C" fn __qdf_nbuf_get_tso_cmn_seg_info(mut osdev: *mut __qdf_device, mut skb: *mut sk_buff, mut tso_info: *mut qdf_tso_cmn_seg_info_t) -> u8 {
    (*(tso_info)).ethproto = vlan_get_protocol(((skb) as *const sk_buff));
    if (((((*(tso_info)).ethproto) as i32)) == ((((((((((8 as i32)) as u16)) as i32)) as u16)) as i32))) {
        let mut ipv4_hdr: *mut iphdr = ip_hdr(((skb) as *const sk_buff));
        (*(tso_info)).ip_id = ((((__fswab16((*(ipv4_hdr)).id)) as i32)) as u16);
        (*(tso_info)).ipv4_csum_en = (((1 as i32)) as u16);
        (*(tso_info)).tcp_ipv4_csum_en = (((1 as i32)) as u16);
        if core::hint::unlikely((((((*(ipv4_hdr)).protocol) as i32)) != ((6 as i32)))) {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TSO IPV4 proto 0x%x not TCP\0".as_ptr()) as *const u8), ((b"__qdf_nbuf_get_tso_cmn_seg_info\0".as_ptr()) as *const u8), (((*(ipv4_hdr)).protocol) as i32));
            return (((1 as i32)) as u8);
        }
    } else {
        if (((((*(tso_info)).ethproto) as i32)) == ((((((((((56710 as i32)) as u16)) as i32)) as u16)) as i32))) {
            (*(tso_info)).tcp_ipv6_csum_en = (((1 as i32)) as u16);
        } else {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TSO: ethertype 0x%x is not supported!\0".as_ptr()) as *const u8), ((b"__qdf_nbuf_get_tso_cmn_seg_info\0".as_ptr()) as *const u8), (((*(tso_info)).ethproto) as i32));
            return (((1 as i32)) as u8);
        }
    }
    (*(tso_info)).l2_len = ((((((((skb_network_header(((skb) as *const sk_buff))) as usize as isize).wrapping_sub((skb_mac_header(((skb) as *const sk_buff))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u16);
    (*(tso_info)).tcphdr = tcp_hdr(((skb) as *const sk_buff));
    (*(tso_info)).tcp_seq_num = __fswab32((*(tcp_hdr(((skb) as *const sk_buff)))).seq);
    (*(tso_info)).eit_hdr = (*(skb)).data;
    (*(tso_info)).eit_hdr_len = ((((((((((skb_transport_header(((skb) as *const sk_buff))) as usize as isize).wrapping_sub((skb_mac_header(((skb) as *const sk_buff))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)).wrapping_add(((tcp_hdrlen(((skb) as *const sk_buff))) as i64)))) as u32);
    (*(tso_info)).eit_hdr_dma_map_addr = qdf_nbuf_tso_map_frag(osdev, (((*(tso_info)).eit_hdr) as *mut core::ffi::c_void), (*(tso_info)).eit_hdr_len, (((1 as i32)) as u32));
    if core::hint::unlikely((!(((*(tso_info)).eit_hdr_dma_map_addr) != 0))) {
        return (((1 as i32)) as u8);
    }
    if (((((*(tso_info)).ethproto) as i32)) == ((((((((((8 as i32)) as u16)) as i32)) as u16)) as i32))) {
        (*(tso_info)).ip_tcp_hdr_len = (((((*(tso_info)).eit_hdr_len).wrapping_sub((((*(tso_info)).l2_len) as u32)))) as u16);
    } else {
        if (((((*(tso_info)).ethproto) as i32)) == ((((((((((56710 as i32)) as u16)) as i32)) as u16)) as i32))) {
            (*(tso_info)).ip_tcp_hdr_len = ((tcp_hdrlen(((skb) as *const sk_buff))) as u16);
        }
    }
    return (0 as u8);
}

// source line 4805
#[inline(always)]
unsafe extern "C" fn __qdf_nbuf_fill_tso_cmn_seg_info(mut curr_seg: *mut qdf_tso_seg_elem_t, mut tso_cmn_info: *mut qdf_tso_cmn_seg_info_t) {
    memset((((((&raw mut (*(curr_seg)).seg)) as *mut qdf_tso_seg_t)) as *mut core::ffi::c_void), (0 as i32), (176u64));
    qdf_tso_flags_t::__bf_set_tso_enable((((&raw mut ((*(curr_seg)).seg).tso_flags)) as *mut qdf_tso_flags_t), (((1 as i32)) as u32));
    qdf_tso_flags_t::__bf_set_ipv4_checksum_en((((&raw mut ((*(curr_seg)).seg).tso_flags)) as *mut qdf_tso_flags_t), (((*(tso_cmn_info)).ipv4_csum_en) as u32));
    qdf_tso_flags_t::__bf_set_tcp_ipv6_checksum_en((((&raw mut ((*(curr_seg)).seg).tso_flags)) as *mut qdf_tso_flags_t), (((*(tso_cmn_info)).tcp_ipv6_csum_en) as u32));
    qdf_tso_flags_t::__bf_set_tcp_ipv4_checksum_en((((&raw mut ((*(curr_seg)).seg).tso_flags)) as *mut qdf_tso_flags_t), (((*(tso_cmn_info)).tcp_ipv4_csum_en) as u32));
    qdf_tso_flags_t::__bf_set_tcp_flags_mask((((&raw mut ((*(curr_seg)).seg).tso_flags)) as *mut qdf_tso_flags_t), (((511 as i32)) as u32));
    qdf_tso_flags_t::__bf_set_ip_id((((&raw mut ((*(curr_seg)).seg).tso_flags)) as *mut qdf_tso_flags_t), (((*(tso_cmn_info)).ip_id) as u32));
    { let __lp = ((&raw mut (*(tso_cmn_info)).ip_id)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    qdf_tso_flags_t::__bf_set_syn((((&raw mut ((*(curr_seg)).seg).tso_flags)) as *mut qdf_tso_flags_t), ((tcphdr::__bf_get_syn((((*(tso_cmn_info)).tcphdr) as *const tcphdr))) as u32));
    qdf_tso_flags_t::__bf_set_rst((((&raw mut ((*(curr_seg)).seg).tso_flags)) as *mut qdf_tso_flags_t), ((tcphdr::__bf_get_rst((((*(tso_cmn_info)).tcphdr) as *const tcphdr))) as u32));
    qdf_tso_flags_t::__bf_set_ack((((&raw mut ((*(curr_seg)).seg).tso_flags)) as *mut qdf_tso_flags_t), ((tcphdr::__bf_get_ack((((*(tso_cmn_info)).tcphdr) as *const tcphdr))) as u32));
    qdf_tso_flags_t::__bf_set_urg((((&raw mut ((*(curr_seg)).seg).tso_flags)) as *mut qdf_tso_flags_t), ((tcphdr::__bf_get_urg((((*(tso_cmn_info)).tcphdr) as *const tcphdr))) as u32));
    qdf_tso_flags_t::__bf_set_ece((((&raw mut ((*(curr_seg)).seg).tso_flags)) as *mut qdf_tso_flags_t), ((tcphdr::__bf_get_ece((((*(tso_cmn_info)).tcphdr) as *const tcphdr))) as u32));
    qdf_tso_flags_t::__bf_set_cwr((((&raw mut ((*(curr_seg)).seg).tso_flags)) as *mut qdf_tso_flags_t), ((tcphdr::__bf_get_cwr((((*(tso_cmn_info)).tcphdr) as *const tcphdr))) as u32));
    (((*(curr_seg)).seg).tso_flags).tcp_seq_num = (*(tso_cmn_info)).tcp_seq_num;
    ((*((((&raw mut ((*(curr_seg)).seg).tso_frags)) as *mut qdf_tso_frag_t)).wrapping_offset(((0 as i32)) as isize))).vaddr = (*(tso_cmn_info)).eit_hdr;
    ((*((((&raw mut ((*(curr_seg)).seg).tso_frags)) as *mut qdf_tso_frag_t)).wrapping_offset(((0 as i32)) as isize))).length = (((*(tso_cmn_info)).eit_hdr_len) as u16);
    ((*(curr_seg)).seg).total_len = ((((*((((&raw mut ((*(curr_seg)).seg).tso_frags)) as *mut qdf_tso_frag_t)).wrapping_offset(((0 as i32)) as isize))).length) as u32);
    ((*((((&raw mut ((*(curr_seg)).seg).tso_frags)) as *mut qdf_tso_frag_t)).wrapping_offset(((0 as i32)) as isize))).paddr = (*(tso_cmn_info)).eit_hdr_dma_map_addr;
    qdf_tso_seg_dbg_record(curr_seg, (((8 as i32)) as i16));
}

// source line 5094
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_get_tso_info(mut osdev: *mut __qdf_device, mut skb: *mut sk_buff, mut tso_info: *mut qdf_tso_info_t) -> u32 {
    let mut tso_cmn_info: qdf_tso_cmn_seg_info_t = core::mem::zeroed::<qdf_tso_cmn_seg_info_t>();
    let mut tso_frag_vaddr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut tso_frag_paddr: u64 = (0 as u64);
    let mut num_seg: u32 = (0 as u32);
    let mut curr_seg: *mut qdf_tso_seg_elem_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_tso_seg_elem_t);
    let mut total_num_seg: *mut qdf_tso_num_seg_elem_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_tso_num_seg_elem_t);
    let mut frag: *mut skb_frag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut skb_frag);
    let mut tso_frag_len: u32 = (0 as u32);
    let mut skb_frag_len: u32 = (0 as u32);
    let mut skb_proc: u32 = (*(skb)).len;
    let mut tso_seg_size: u32 = (((*(((skb_end_pointer(((skb) as *const sk_buff))) as *mut skb_shared_info))).gso_size) as u32);
    let mut j: i32 = (0 as i32);
    let mut byte_8_align_offset: u8 = 0 as u8;
    memset((((((&raw mut (tso_cmn_info))) as *mut qdf_tso_cmn_seg_info_t)) as *mut core::ffi::c_void), (0 as i32), (56u64));
    total_num_seg = (*(tso_info)).tso_num_seg_list;
    curr_seg = (*(tso_info)).tso_seg_list;
    ((*(total_num_seg)).num_seg).tso_cmn_num_seg = (0 as u32);
    byte_8_align_offset = qdf_nbuf_adj_tso_frag(skb);
    if core::hint::unlikely((__qdf_nbuf_get_tso_cmn_seg_info(osdev, skb, (((&raw mut (tso_cmn_info))) as *mut qdf_tso_cmn_seg_info_t))) != 0) {
        qdf_trace_msg((((56 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: TSO: error getting common segment info\0".as_ptr()) as *const u8), ((b"__qdf_nbuf_get_tso_info\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    skb_frag_len = skb_headlen(((skb) as *const sk_buff));
    { let __old = skb_frag_len; let __nv = __old.wrapping_sub((tso_cmn_info).eit_hdr_len); skb_frag_len = __nv; __nv };
    { let __old = skb_proc; let __nv = __old.wrapping_sub((tso_cmn_info).eit_hdr_len); skb_proc = __nv; __nv };
    tso_frag_vaddr = (((((*(skb)).data).wrapping_offset(((tso_cmn_info).eit_hdr_len) as isize)).wrapping_offset((((byte_8_align_offset) as i32)) as isize)) as *mut core::ffi::c_void);
    tso_frag_len = { let mut __UNIQUE_ID_x__1239: u32 = skb_frag_len;
let mut __UNIQUE_ID_y__1240: u32 = tso_seg_size;
{
    {
    }
}
(if ((__UNIQUE_ID_x__1239) < (__UNIQUE_ID_y__1240)) { __UNIQUE_ID_x__1239 } else { __UNIQUE_ID_y__1240 }) };
    if ((tso_frag_len) != ((0 as u32))) {
        tso_frag_paddr = qdf_nbuf_tso_map_frag(osdev, tso_frag_vaddr, tso_frag_len, (((1 as i32)) as u32));
        if core::hint::unlikely((!((tso_frag_paddr) != 0))) {
            return (0 as u32);
        }
    }
    num_seg = (*(tso_info)).num_segs;
    (*(tso_info)).num_segs = (0 as u32);
    (*(tso_info)).is_tso = (((1 as i32)) as u8);
    '__kf_loop_1: while (((num_seg) != 0) && (!(curr_seg).is_null())) {
        let mut i: i32 = (1 as i32);
        let mut more_tso_frags: u8 = (((1 as i32)) as u8);
        ((*(curr_seg)).seg).num_frags = (0 as u32);
        { let __lp = ((&raw mut (*(tso_info)).num_segs)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        { let __lp = ((&raw mut ((*(total_num_seg)).num_seg).tso_cmn_num_seg)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        __qdf_nbuf_fill_tso_cmn_seg_info(curr_seg, (((&raw mut (tso_cmn_info))) as *mut qdf_tso_cmn_seg_info_t));
        if ((num_seg) == ((((1 as i32)) as u32))) {
            qdf_tso_flags_t::__bf_set_psh((((&raw mut ((*(curr_seg)).seg).tso_flags)) as *mut qdf_tso_flags_t), ((tcphdr::__bf_get_psh((((tso_cmn_info).tcphdr) as *const tcphdr))) as u32));
        }
        if core::hint::unlikely(((skb_proc) == ((0 as u32)))) {
            return (*(tso_info)).num_segs;
        }
        qdf_tso_flags_t::__bf_set_ip_len((((&raw mut ((*(curr_seg)).seg).tso_flags)) as *mut qdf_tso_flags_t), (((tso_cmn_info).ip_tcp_hdr_len) as u32));
        qdf_tso_flags_t::__bf_set_l2_len((((&raw mut ((*(curr_seg)).seg).tso_flags)) as *mut qdf_tso_flags_t), (((tso_cmn_info).l2_len) as u32));
        { let __lp = ((&raw mut ((*(curr_seg)).seg).num_frags)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        '__kf_loop_2: while (more_tso_frags) != 0 {
            if ((tso_frag_len) != ((0 as u32))) {
                ((*((((&raw mut ((*(curr_seg)).seg).tso_frags)) as *mut qdf_tso_frag_t)).wrapping_offset((i) as isize))).vaddr = ((tso_frag_vaddr) as *mut u8);
                ((*((((&raw mut ((*(curr_seg)).seg).tso_frags)) as *mut qdf_tso_frag_t)).wrapping_offset((i) as isize))).length = ((tso_frag_len) as u16);
                { let __lp = ((&raw mut ((*(curr_seg)).seg).total_len)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(tso_frag_len); *__lp = __nv; __nv };
                { let __bp = (((&raw mut ((*(curr_seg)).seg).tso_flags)) as *mut qdf_tso_flags_t); let __old = qdf_tso_flags_t::__bf_get_ip_len(__bp as *const qdf_tso_flags_t); let __nv = __old.wrapping_add(tso_frag_len); qdf_tso_flags_t::__bf_set_ip_len(__bp, __nv); __nv };
                { let __lp = ((&raw mut ((*(curr_seg)).seg).num_frags)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                skb_proc = ((skb_proc).wrapping_sub(tso_frag_len));
                { let __lp = ((&raw mut (tso_cmn_info).tcp_seq_num)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(tso_frag_len); *__lp = __nv; __nv };
                ((*((((&raw mut ((*(curr_seg)).seg).tso_frags)) as *mut qdf_tso_frag_t)).wrapping_offset((i) as isize))).paddr = tso_frag_paddr;
                {
                    if core::hint::unlikely((!((((*((((&raw mut ((*(curr_seg)).seg).tso_frags)) as *mut qdf_tso_frag_t)).wrapping_offset((i) as isize))).paddr) != 0))) {
                        { {
}
_printk(((b"\x013Assertion failed! %s:%s %s:%d\n\0".as_ptr()) as *const u8), ((b"curr_seg->seg.tso_frags[i].paddr\0".as_ptr()) as *mut u8), ((b"__qdf_nbuf_get_tso_info\0".as_ptr()) as *const u8), ((b"cmn/qdf/linux/src/qdf_nbuf.c\0".as_ptr()) as *mut u8), (5196 as i32)) };
                        dump_stack();
                        {
                            {
                            }
                        }
                    }
                }
            }
            if (!((skb_proc) != 0)) {
                return (*(tso_info)).num_segs;
            }
            if ((tso_frag_len) < (tso_seg_size)) {
                more_tso_frags = (((1 as i32)) as u8);
                if ((tso_frag_len) != ((0 as u32))) {
                    tso_seg_size = ((tso_seg_size).wrapping_sub(tso_frag_len));
                    { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
                    if ((((*(curr_seg)).seg).num_frags) == ((((6 as i32)) as u32))) {
                        more_tso_frags = (0 as u8);
                        i = (1 as i32);
                        tso_seg_size = (((*(((skb_end_pointer(((skb) as *const sk_buff))) as *mut skb_shared_info))).gso_size) as u32);
                    }
                }
            } else {
                more_tso_frags = (0 as u8);
                i = (1 as i32);
                tso_seg_size = (((*(((skb_end_pointer(((skb) as *const sk_buff))) as *mut skb_shared_info))).gso_size) as u32);
            }
            if ((((tso_frag_len) != ((0 as u32)))) && (((tso_frag_len) < (skb_frag_len)))) {
                tso_frag_vaddr = (((tso_frag_vaddr) as *mut u8).wrapping_offset((tso_frag_len) as isize) as *mut core::ffi::c_void);
                skb_frag_len = ((skb_frag_len).wrapping_sub(tso_frag_len));
                tso_frag_len = { let mut __UNIQUE_ID_x__1242: u32 = skb_frag_len;
let mut __UNIQUE_ID_y__1243: u32 = tso_seg_size;
{
    {
    }
}
(if ((__UNIQUE_ID_x__1242) < (__UNIQUE_ID_y__1243)) { __UNIQUE_ID_x__1242 } else { __UNIQUE_ID_y__1243 }) };
            } else {
                if (((((*(((skb_end_pointer(((skb) as *const sk_buff))) as *mut skb_shared_info))).nr_frags) as i32)) == ((0 as i32))) {
                    qdf_trace_msg((((56 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: TSO: nr_frags == 0!\0".as_ptr()) as *const u8), ((b"__qdf_nbuf_get_tso_info\0".as_ptr()) as *const u8));
                    return (0 as u32);
                }
                if ((j) >= ((((*(((skb_end_pointer(((skb) as *const sk_buff))) as *mut skb_shared_info))).nr_frags) as i32))) {
                    qdf_trace_msg((((56 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: TSO: nr_frags %d j %d\0".as_ptr()) as *const u8), ((b"__qdf_nbuf_get_tso_info\0".as_ptr()) as *const u8), (((*(((skb_end_pointer(((skb) as *const sk_buff))) as *mut skb_shared_info))).nr_frags) as i32), j);
                    return (0 as u32);
                }
                frag = (((((((&raw mut (*(((skb_end_pointer(((skb) as *const sk_buff))) as *mut skb_shared_info))).frags)) as *mut skb_frag)).wrapping_offset((j) as isize))) as *mut skb_frag);
                skb_frag_len = skb_frag_size(((frag) as *const skb_frag));
                tso_frag_len = { let mut __UNIQUE_ID_x__1245: u32 = skb_frag_len;
let mut __UNIQUE_ID_y__1246: u32 = tso_seg_size;
{
    {
    }
}
(if ((__UNIQUE_ID_x__1245) < (__UNIQUE_ID_y__1246)) { __UNIQUE_ID_x__1245 } else { __UNIQUE_ID_y__1246 }) };
                tso_frag_vaddr = skb_frag_address_safe(((frag) as *const skb_frag));
                { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old };
            }
            if (!(!(tso_frag_vaddr).is_null())) {
                return (0 as u32);
            }
            tso_frag_paddr = qdf_nbuf_tso_map_frag(osdev, tso_frag_vaddr, tso_frag_len, (((1 as i32)) as u32));
            if core::hint::unlikely((!((tso_frag_paddr) != 0))) {
                return (0 as u32);
            }
        }
        { let __old = num_seg; let __nv = (__old).wrapping_sub(1); num_seg = __nv; __old };
        if (!((num_seg) != 0)) {
            qdf_tso_flags_t::__bf_set_fin((((&raw mut ((*(curr_seg)).seg).tso_flags)) as *mut qdf_tso_flags_t), ((tcphdr::__bf_get_fin((((tso_cmn_info).tcphdr) as *const tcphdr))) as u32));
        }
        qdf_tso_seg_dbg_record(curr_seg, (((6 as i32)) as i16));
        curr_seg = (*(curr_seg)).next;
    }
    return (*(tso_info)).num_segs;
}

// source line 5294
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_unmap_tso_segment(mut osdev: *mut __qdf_device, mut tso_seg: *mut qdf_tso_seg_elem_t, mut is_last_seg: bool) {
    let mut num_frags: u32 = 0 as u32;
    '__lbl_last_seg_free_first_frag: {
        num_frags = (0 as u32);
        if ((((*(tso_seg)).seg).num_frags) > ((0 as u32))) {
            num_frags = ((((*(tso_seg)).seg).num_frags).wrapping_sub((((1 as i32)) as u32)));
        }
        if ((num_frags) < ((((1 as i32)) as u32))) {
            if (((((is_last_seg) as i32)) != 0) && (((((*(tso_seg)).seg).num_frags) == ((((1 as i32)) as u32))))) {
                break '__lbl_last_seg_free_first_frag;
            }
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ERROR: num of frags in a tso segment is %d\0".as_ptr()) as *const u8), ((b"__qdf_nbuf_unmap_tso_segment\0".as_ptr()) as *const u8), ((num_frags).wrapping_add((((1 as i32)) as u32))));
            return;
        }
        '__kf_loop_1: while (num_frags) != 0 {
            if (((0 as u64)) == (((*((((&raw mut ((*(tso_seg)).seg).tso_frags)) as *mut qdf_tso_frag_t)).wrapping_offset((num_frags) as isize))).paddr)) {
                qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ERROR: TSO seg frag %d mapped physical address is NULL\0".as_ptr()) as *const u8), ((b"__qdf_nbuf_unmap_tso_segment\0".as_ptr()) as *const u8), num_frags);
                return;
            }
            qdf_nbuf_tso_unmap_frag(osdev, ((*((((&raw mut ((*(tso_seg)).seg).tso_frags)) as *mut qdf_tso_frag_t)).wrapping_offset((num_frags) as isize))).paddr, ((((*((((&raw mut ((*(tso_seg)).seg).tso_frags)) as *mut qdf_tso_frag_t)).wrapping_offset((num_frags) as isize))).length) as u32), (((1 as i32)) as u32));
            ((*((((&raw mut ((*(tso_seg)).seg).tso_frags)) as *mut qdf_tso_frag_t)).wrapping_offset((num_frags) as isize))).paddr = (0 as u64);
            { let __old = num_frags; let __nv = (__old).wrapping_sub(1); num_frags = __nv; __old };
            qdf_tso_seg_dbg_record(tso_seg, (((11 as i32)) as i16));
        }
    } // label: last_seg_free_first_frag
    if is_last_seg {
        if (((0 as u64)) == (((*((((&raw mut ((*(tso_seg)).seg).tso_frags)) as *mut qdf_tso_frag_t)).wrapping_offset(((0 as i32)) as isize))).paddr)) {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ERROR: TSO seg frag 0 mapped physical address is NULL\0".as_ptr()) as *const u8), ((b"__qdf_nbuf_unmap_tso_segment\0".as_ptr()) as *const u8));
            return;
        }
        qdf_nbuf_tso_unmap_frag(osdev, ((*((((&raw mut ((*(tso_seg)).seg).tso_frags)) as *mut qdf_tso_frag_t)).wrapping_offset(((0 as i32)) as isize))).paddr, ((((*((((&raw mut ((*(tso_seg)).seg).tso_frags)) as *mut qdf_tso_frag_t)).wrapping_offset(((0 as i32)) as isize))).length) as u32), (((1 as i32)) as u32));
        ((*((((&raw mut ((*(tso_seg)).seg).tso_frags)) as *mut qdf_tso_frag_t)).wrapping_offset(((0 as i32)) as isize))).paddr = (0 as u64);
        qdf_tso_seg_dbg_record(tso_seg, (((12 as i32)) as i16));
    }
}

// source line 5355
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_get_tcp_payload_len(mut skb: *mut sk_buff) -> u64 {
    let mut packet_len: u64 = (((((((*(skb)).len) as i64)).wrapping_sub(((((((((skb_transport_header(((skb) as *const sk_buff))) as usize as isize).wrapping_sub((skb_mac_header(((skb) as *const sk_buff))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)).wrapping_add(((tcp_hdrlen(((skb) as *const sk_buff))) as i64)))))) as u64);
    return packet_len;
}

// source line 5369
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_get_tso_num_seg(mut skb: *mut sk_buff) -> u32 {
    let mut tso_seg_size: u32 = (((*(((skb_end_pointer(((skb) as *const sk_buff))) as *mut skb_shared_info))).gso_size) as u32);
    let mut remainder: u32 = 0 as u32;
    let mut num_segs: u32 = (0 as u32);
    let mut skb_nr_frags: u8 = (*(((skb_end_pointer(((skb) as *const sk_buff))) as *mut skb_shared_info))).nr_frags;
    let mut frags_per_tso: u8 = (0 as u8);
    let mut skb_frag_len: u32 = (0 as u32);
    let mut eit_hdr_len: u32 = ((((((((((skb_transport_header(((skb) as *const sk_buff))) as usize as isize).wrapping_sub((skb_mac_header(((skb) as *const sk_buff))) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)).wrapping_add(((tcp_hdrlen(((skb) as *const sk_buff))) as i64)))) as u32);
    let mut frag: *mut skb_frag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut skb_frag);
    let mut j: i32 = (0 as i32);
    let mut temp_num_seg: u32 = (0 as u32);
    skb_frag_len = ((skb_headlen(((skb) as *const sk_buff))).wrapping_sub(eit_hdr_len));
    remainder = { let __a: u32 = skb_frag_len; let __b: u32 = tso_seg_size; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
    num_segs = { let __a: u32 = skb_frag_len; let __b: u32 = tso_seg_size; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    if (remainder) != 0 {
        if (!((skb_nr_frags) != 0)) {
            { let __old = num_segs; let __nv = (__old).wrapping_add(1); num_segs = __nv; __old };
        } else {
            { let __old = frags_per_tso; let __nv = (__old).wrapping_add(1); frags_per_tso = __nv; __old };
        }
    }
    '__kf_loop_1: while (skb_nr_frags) != 0 {
        if ((j) >= ((((*(((skb_end_pointer(((skb) as *const sk_buff))) as *mut skb_shared_info))).nr_frags) as i32))) {
            qdf_trace_msg((((56 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: TSO: nr_frags %d j %d\0".as_ptr()) as *const u8), ((b"__qdf_nbuf_get_tso_num_seg\0".as_ptr()) as *const u8), (((*(((skb_end_pointer(((skb) as *const sk_buff))) as *mut skb_shared_info))).nr_frags) as i32), j);
            return (0 as u32);
        }
        frag = (((((((&raw mut (*(((skb_end_pointer(((skb) as *const sk_buff))) as *mut skb_shared_info))).frags)) as *mut skb_frag)).wrapping_offset((j) as isize))) as *mut skb_frag);
        skb_frag_len = skb_frag_size(((frag) as *const skb_frag));
        temp_num_seg = num_segs;
        { let __old = remainder; let __nv = __old.wrapping_add(skb_frag_len); remainder = __nv; __nv };
        { let __old = num_segs; let __nv = __old.wrapping_add({ let __a: u32 = remainder; let __b: u32 = tso_seg_size; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }); num_segs = __nv; __nv };
        remainder = { let __a: u32 = remainder; let __b: u32 = tso_seg_size; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
        { let __old = skb_nr_frags; let __nv = (__old).wrapping_sub(1); skb_nr_frags = __nv; __old };
        if (remainder) != 0 {
            if ((num_segs) > (temp_num_seg)) {
                frags_per_tso = (0 as u8);
            }
            { let __old = frags_per_tso; let __nv = (__old).wrapping_add(1); frags_per_tso = __nv; __old };
            if ((((frags_per_tso) as i32)) == ((5 as i32))) {
                { let __old = num_segs; let __nv = (__old).wrapping_add(1); num_segs = __nv; __old };
                frags_per_tso = (0 as u8);
                remainder = (0 as u32);
            }
            if (((!((skb_nr_frags) != 0))) && ((remainder) != 0)) {
                { let __old = num_segs; let __nv = (__old).wrapping_add(1); num_segs = __nv; __old };
                frags_per_tso = (0 as u8);
            }
        } else {
            frags_per_tso = (0 as u8);
        }
        { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old };
    }
    return num_segs;
}

// source line 5553
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_dmaaddr_to_32s(mut dmaaddr: u64, mut lo: *mut u32, mut hi: *mut u32) {
    {
        (*(lo)) = ((((dmaaddr) & ((((4294967295 as u32)) as u64)))) as u32);
        (*(hi)) = ((((((dmaaddr) >> (((16 as i32)) as u32))) >> (((16 as i32)) as u32))) as u32);
    }
}

// source line 5567
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_inc_users(mut skb: *mut sk_buff) -> *mut sk_buff {
    refcount_inc((((&raw mut (*(skb)).users)) as *mut refcount_struct));
    return skb;
}

// source line 5574
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_get_users(mut skb: *mut sk_buff) -> i32 {
    return ((refcount_read((((((&raw mut (*(skb)).users)) as *mut refcount_struct)) as *const refcount_struct))) as i32);
}

// source line 5580
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_ref(mut skb: *mut sk_buff) {
    skb_get(skb);
}

// source line 5586
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_shared(mut skb: *mut sk_buff) -> i32 {
    return skb_shared(((skb) as *const sk_buff));
}

// source line 5593
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_dmamap_create(mut osdev: *mut __qdf_device, mut dmap: *mut *mut __qdf_dma_map) -> u32 {
    let mut error: u32 = (0 as u32);
    (*(dmap)) = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((32u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((32u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut __qdf_dma_map);
    if (!(!((*(dmap))).is_null())) {
        error = (((2 as i32)) as u32);
    }
    return error;
}

// source line 5609
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_dmamap_destroy(mut osdev: *mut __qdf_device, mut dmap: *mut __qdf_dma_map) {
    kfree(((dmap) as *const core::ffi::c_void));
}

// source line 5641
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_map_nbytes(mut osdev: *mut __qdf_device, mut skb: *mut sk_buff, mut dir: u32, mut nbytes: i32) -> u32 {
    return __qdf_nbuf_map_nbytes_single(osdev, skb, dir, nbytes);
}

// source line 5652
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_unmap_nbytes(mut osdev: *mut __qdf_device, mut skb: *mut sk_buff, mut dir: u32, mut nbytes: i32) {
    __qdf_nbuf_unmap_nbytes_single(osdev, skb, dir, nbytes);
}

// source line 5669
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_dma_map_info(mut bmap: *mut __qdf_dma_map, mut sg: *mut qdf_dma_map_info) {
    memcpy((((((&raw mut (*(sg)).dma_segs)) as *mut __dma_segs)) as *mut core::ffi::c_void), (((((&raw mut (*(bmap)).seg)) as *mut __qdf_segment)) as *const core::ffi::c_void), (((((*(bmap)).nsegs) as u64)).wrapping_mul((16u64))));
    (*(sg)).nsegs = (*(bmap)).nsegs;
}

// source line 5722
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_frag_info(mut skb: *mut sk_buff, mut sg: *mut qdf_sglist) {
    ((*((((&raw mut (*(sg)).sg_segs)) as *mut __sg_segs)).wrapping_offset(((0 as i32)) as isize))).vaddr = (*(skb)).data;
    ((*((((&raw mut (*(sg)).sg_segs)) as *mut __sg_segs)).wrapping_offset(((0 as i32)) as isize))).len = (*(skb)).len;
    (*(sg)).nsegs = (((1 as i32)) as u32);
}

// source line 5732
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_get_frag_size(mut nbuf: *mut sk_buff, mut cur_frag: u32) -> u32 {
    let mut sh: *mut skb_shared_info = ((skb_end_pointer(((nbuf) as *const sk_buff))) as *mut skb_shared_info);
    let mut frag: *const skb_frag = ((((((&raw mut (*(sh)).frags)) as *mut skb_frag)).wrapping_offset((cur_frag) as isize)) as *const skb_frag);
    return skb_frag_size(frag);
}

// source line 5753
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_frag_map(mut osdev: *mut __qdf_device, mut nbuf: *mut sk_buff, mut offset: i32, mut dir: u32, mut cur_frag: i32) -> u32 {
    let mut paddr: u64 = 0 as u64;
    let mut frag_len: u64 = 0 as u64;
    let mut sh: *mut skb_shared_info = ((skb_end_pointer(((nbuf) as *const sk_buff))) as *mut skb_shared_info);
    let mut frag: *const skb_frag = ((((((&raw mut (*(sh)).frags)) as *mut skb_frag)).wrapping_offset((cur_frag) as isize)) as *const skb_frag);
    frag_len = ((skb_frag_size(frag)) as u64);
    (((((*((((((&raw mut (*(nbuf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).tx).pa_ts).paddr).dma_addr = { let __v: u64 = __skb_frag_dma_map((*(osdev)).dev, frag, ((offset) as u64), frag_len, __qdf_dma_dir_to_os(dir)); paddr = __v; __v };
    return (((if (dma_mapping_error((*(osdev)).dev, paddr)) != 0 { (5 as i32) } else { (0 as i32) })) as u32);
}

// source line 5772
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_dmamap_set_cb(mut dmap: *mut __qdf_dma_map, mut cb: *mut core::ffi::c_void, mut arg: *mut core::ffi::c_void) {
    return;
}

// source line 5793
unsafe extern "C" fn __qdf_nbuf_sync_single_for_cpu(mut osdev: *mut __qdf_device, mut buf: *mut sk_buff, mut dir: u32) {
    if (((0 as u64)) == (((*((((((&raw mut (*(buf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).paddr).dma_addr)) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ERROR: NBUF mapped physical address is NULL\0".as_ptr()) as *const u8), ((b"__qdf_nbuf_sync_single_for_cpu\0".as_ptr()) as *const u8));
        return;
    }
    dma_sync_single_for_cpu((*(osdev)).dev, ((*((((((&raw mut (*(buf)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).paddr).dma_addr, ((((skb_end_offset(((buf) as *const sk_buff))).wrapping_sub(skb_headroom(((buf) as *const sk_buff))))) as u64), __qdf_dma_dir_to_os(dir));
}

// source line 5807
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_sync_for_cpu(mut osdev: *mut __qdf_device, mut skb: *mut sk_buff, mut dir: u32) {
    __qdf_nbuf_sync_single_for_cpu(osdev, skb, dir);
}

// source line 5830
unsafe extern "C" fn qdf_nbuf_update_radiotap_vht_flags(mut rx_status: *mut mon_rx_status, mut rtap_buf: *mut i8, mut rtap_len: u32) -> u32 {
    let mut vht_flags: u16 = (0 as u16);
    let mut rx_user_status: *mut mon_rx_user_status = (*(rx_status)).rx_user_status;
    rtap_len = ((((rtap_len).wrapping_add((1 as u32)))) & ((!((1 as u32)))));
    { let __old = vht_flags; let __nv = (__old | ((((245 as i32)) as u16))); vht_flags = __nv; __nv };
    put_unaligned_le16(vht_flags, ((((((rtap_buf).wrapping_offset((rtap_len) as isize))) as *mut i8)) as *mut core::ffi::c_void));
    { let __old = rtap_len; let __nv = __old.wrapping_add((((2 as i32)) as u32)); rtap_len = __nv; __nv };
    { let __lp = (((rtap_buf).wrapping_offset((rtap_len) as isize))) as *mut i8; let __old = *__lp; let __nv = (__old | ((((((((((if (((mon_rx_status::__bf_get_is_stbc(((rx_status) as *const mon_rx_status))) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) | ((if (((mon_rx_status::__bf_get_sgi(((rx_status) as *const mon_rx_status))) as i32)) != 0 { (4 as i32) } else { (0 as i32) })))) | ((if (((mon_rx_status::__bf_get_ldpc(((rx_status) as *const mon_rx_status))) as i32)) != 0 { (16 as i32) } else { (0 as i32) })))) | ((if (((mon_rx_status::__bf_get_beamformed(((rx_status) as *const mon_rx_status))) as i32)) != 0 { (32 as i32) } else { (0 as i32) })))) as i8))); *__lp = __nv; __nv };
    { let __old = rtap_len; let __nv = __old.wrapping_add((((1 as i32)) as u32)); rtap_len = __nv; __nv };
    if (!(!(rx_user_status).is_null())) {
        match (((((*(rx_status)).vht_flag_values2) as i32)) as i128) {
            0 => '__kf_sw_1: {
                (*(rtap_buf).wrapping_offset((rtap_len) as isize)) = (0 as i8);
                break '__kf_sw_1;
            },
            1 => '__kf_sw_1: {
                (*(rtap_buf).wrapping_offset((rtap_len) as isize)) = (((1 as i32)) as i8);
                break '__kf_sw_1;
            },
            2 => '__kf_sw_1: {
                (*(rtap_buf).wrapping_offset((rtap_len) as isize)) = (((4 as i32)) as i8);
                break '__kf_sw_1;
            },
            3 => '__kf_sw_1: {
                (*(rtap_buf).wrapping_offset((rtap_len) as isize)) = (((11 as i32)) as i8);
                break '__kf_sw_1;
            },
            _ => {}
        }
        { let __old = rtap_len; let __nv = __old.wrapping_add((((1 as i32)) as u32)); rtap_len = __nv; __nv };
        (*(rtap_buf).wrapping_offset((rtap_len) as isize)) = (((*((((&raw mut (*(rx_status)).vht_flag_values3)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i8);
        { let __old = rtap_len; let __nv = __old.wrapping_add((((1 as i32)) as u32)); rtap_len = __nv; __nv };
        (*(rtap_buf).wrapping_offset((rtap_len) as isize)) = (((*((((&raw mut (*(rx_status)).vht_flag_values3)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i8);
        { let __old = rtap_len; let __nv = __old.wrapping_add((((1 as i32)) as u32)); rtap_len = __nv; __nv };
        (*(rtap_buf).wrapping_offset((rtap_len) as isize)) = (((*((((&raw mut (*(rx_status)).vht_flag_values3)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i8);
        { let __old = rtap_len; let __nv = __old.wrapping_add((((1 as i32)) as u32)); rtap_len = __nv; __nv };
        (*(rtap_buf).wrapping_offset((rtap_len) as isize)) = (((*((((&raw mut (*(rx_status)).vht_flag_values3)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i8);
        { let __old = rtap_len; let __nv = __old.wrapping_add((((1 as i32)) as u32)); rtap_len = __nv; __nv };
        (*(rtap_buf).wrapping_offset((rtap_len) as isize)) = (((*(rx_status)).vht_flag_values4) as i8);
        { let __old = rtap_len; let __nv = __old.wrapping_add((((1 as i32)) as u32)); rtap_len = __nv; __nv };
        (*(rtap_buf).wrapping_offset((rtap_len) as isize)) = (((*(rx_status)).vht_flag_values5) as i8);
        { let __old = rtap_len; let __nv = __old.wrapping_add((((1 as i32)) as u32)); rtap_len = __nv; __nv };
        put_unaligned_le16((*(rx_status)).vht_flag_values6, ((((((rtap_buf).wrapping_offset((rtap_len) as isize))) as *mut i8)) as *mut core::ffi::c_void));
        { let __old = rtap_len; let __nv = __old.wrapping_add((((2 as i32)) as u32)); rtap_len = __nv; __nv };
    } else {
        match (((((*(rx_user_status)).vht_flag_values2) as i32)) as i128) {
            0 => '__kf_sw_2: {
                (*(rtap_buf).wrapping_offset((rtap_len) as isize)) = (0 as i8);
                break '__kf_sw_2;
            },
            1 => '__kf_sw_2: {
                (*(rtap_buf).wrapping_offset((rtap_len) as isize)) = (((1 as i32)) as i8);
                break '__kf_sw_2;
            },
            2 => '__kf_sw_2: {
                (*(rtap_buf).wrapping_offset((rtap_len) as isize)) = (((4 as i32)) as i8);
                break '__kf_sw_2;
            },
            3 => '__kf_sw_2: {
                (*(rtap_buf).wrapping_offset((rtap_len) as isize)) = (((11 as i32)) as i8);
                break '__kf_sw_2;
            },
            _ => {}
        }
        { let __old = rtap_len; let __nv = __old.wrapping_add((((1 as i32)) as u32)); rtap_len = __nv; __nv };
        (*(rtap_buf).wrapping_offset((rtap_len) as isize)) = (((*((((&raw mut (*(rx_user_status)).vht_flag_values3)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i8);
        { let __old = rtap_len; let __nv = __old.wrapping_add((((1 as i32)) as u32)); rtap_len = __nv; __nv };
        (*(rtap_buf).wrapping_offset((rtap_len) as isize)) = (((*((((&raw mut (*(rx_user_status)).vht_flag_values3)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i8);
        { let __old = rtap_len; let __nv = __old.wrapping_add((((1 as i32)) as u32)); rtap_len = __nv; __nv };
        (*(rtap_buf).wrapping_offset((rtap_len) as isize)) = (((*((((&raw mut (*(rx_user_status)).vht_flag_values3)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i8);
        { let __old = rtap_len; let __nv = __old.wrapping_add((((1 as i32)) as u32)); rtap_len = __nv; __nv };
        (*(rtap_buf).wrapping_offset((rtap_len) as isize)) = (((*((((&raw mut (*(rx_user_status)).vht_flag_values3)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i8);
        { let __old = rtap_len; let __nv = __old.wrapping_add((((1 as i32)) as u32)); rtap_len = __nv; __nv };
        (*(rtap_buf).wrapping_offset((rtap_len) as isize)) = (((*(rx_user_status)).vht_flag_values4) as i8);
        { let __old = rtap_len; let __nv = __old.wrapping_add((((1 as i32)) as u32)); rtap_len = __nv; __nv };
        (*(rtap_buf).wrapping_offset((rtap_len) as isize)) = (((*(rx_user_status)).vht_flag_values5) as i8);
        { let __old = rtap_len; let __nv = __old.wrapping_add((((1 as i32)) as u32)); rtap_len = __nv; __nv };
        put_unaligned_le16((*(rx_user_status)).vht_flag_values6, ((((((rtap_buf).wrapping_offset((rtap_len) as isize))) as *mut i8)) as *mut core::ffi::c_void));
        { let __old = rtap_len; let __nv = __old.wrapping_add((((2 as i32)) as u32)); rtap_len = __nv; __nv };
    }
    return rtap_len;
}

// source line 5938
unsafe extern "C" fn qdf_nbuf_update_radiotap_he_flags(mut rx_status: *mut mon_rx_status, mut rtap_buf: *mut i8, mut rtap_len: u32) -> u32 {
    let mut rx_user_status: *mut mon_rx_user_status = (*(rx_status)).rx_user_status;
    rtap_len = ((((rtap_len).wrapping_add((1 as u32)))) & ((!((1 as u32)))));
    if (!(!(rx_user_status).is_null())) {
        put_unaligned_le16((*(rx_status)).he_data1, ((((((rtap_buf).wrapping_offset((rtap_len) as isize))) as *mut i8)) as *mut core::ffi::c_void));
        { let __old = rtap_len; let __nv = __old.wrapping_add((((2 as i32)) as u32)); rtap_len = __nv; __nv };
        put_unaligned_le16((*(rx_status)).he_data2, ((((((rtap_buf).wrapping_offset((rtap_len) as isize))) as *mut i8)) as *mut core::ffi::c_void));
        { let __old = rtap_len; let __nv = __old.wrapping_add((((2 as i32)) as u32)); rtap_len = __nv; __nv };
        put_unaligned_le16((*(rx_status)).he_data3, ((((((rtap_buf).wrapping_offset((rtap_len) as isize))) as *mut i8)) as *mut core::ffi::c_void));
        { let __old = rtap_len; let __nv = __old.wrapping_add((((2 as i32)) as u32)); rtap_len = __nv; __nv };
        put_unaligned_le16((*(rx_status)).he_data4, ((((((rtap_buf).wrapping_offset((rtap_len) as isize))) as *mut i8)) as *mut core::ffi::c_void));
        { let __old = rtap_len; let __nv = __old.wrapping_add((((2 as i32)) as u32)); rtap_len = __nv; __nv };
        put_unaligned_le16((*(rx_status)).he_data5, ((((((rtap_buf).wrapping_offset((rtap_len) as isize))) as *mut i8)) as *mut core::ffi::c_void));
        { let __old = rtap_len; let __nv = __old.wrapping_add((((2 as i32)) as u32)); rtap_len = __nv; __nv };
        put_unaligned_le16((*(rx_status)).he_data6, ((((((rtap_buf).wrapping_offset((rtap_len) as isize))) as *mut i8)) as *mut core::ffi::c_void));
        { let __old = rtap_len; let __nv = __old.wrapping_add((((2 as i32)) as u32)); rtap_len = __nv; __nv };
    } else {
        put_unaligned_le16((((((((*(rx_user_status)).he_data1) as i32)) | ((((*(rx_status)).he_data1) as i32)))) as u16), ((((((rtap_buf).wrapping_offset((rtap_len) as isize))) as *mut i8)) as *mut core::ffi::c_void));
        { let __old = rtap_len; let __nv = __old.wrapping_add((((2 as i32)) as u32)); rtap_len = __nv; __nv };
        put_unaligned_le16((((((((*(rx_user_status)).he_data2) as i32)) | ((((*(rx_status)).he_data2) as i32)))) as u16), ((((((rtap_buf).wrapping_offset((rtap_len) as isize))) as *mut i8)) as *mut core::ffi::c_void));
        { let __old = rtap_len; let __nv = __old.wrapping_add((((2 as i32)) as u32)); rtap_len = __nv; __nv };
        put_unaligned_le16((((((((*(rx_user_status)).he_data3) as i32)) | ((((*(rx_status)).he_data3) as i32)))) as u16), ((((((rtap_buf).wrapping_offset((rtap_len) as isize))) as *mut i8)) as *mut core::ffi::c_void));
        { let __old = rtap_len; let __nv = __old.wrapping_add((((2 as i32)) as u32)); rtap_len = __nv; __nv };
        put_unaligned_le16((((((((*(rx_user_status)).he_data4) as i32)) | ((((*(rx_status)).he_data4) as i32)))) as u16), ((((((rtap_buf).wrapping_offset((rtap_len) as isize))) as *mut i8)) as *mut core::ffi::c_void));
        { let __old = rtap_len; let __nv = __old.wrapping_add((((2 as i32)) as u32)); rtap_len = __nv; __nv };
        put_unaligned_le16((((((((*(rx_user_status)).he_data5) as i32)) | ((((*(rx_status)).he_data5) as i32)))) as u16), ((((((rtap_buf).wrapping_offset((rtap_len) as isize))) as *mut i8)) as *mut core::ffi::c_void));
        { let __old = rtap_len; let __nv = __old.wrapping_add((((2 as i32)) as u32)); rtap_len = __nv; __nv };
        put_unaligned_le16((((((((*(rx_user_status)).he_data6) as i32)) | ((((*(rx_status)).he_data6) as i32)))) as u16), ((((((rtap_buf).wrapping_offset((rtap_len) as isize))) as *mut i8)) as *mut core::ffi::c_void));
        { let __old = rtap_len; let __nv = __old.wrapping_add((((2 as i32)) as u32)); rtap_len = __nv; __nv };
    }
    return rtap_len;
}

// source line 6008
unsafe extern "C" fn qdf_nbuf_update_radiotap_he_mu_flags(mut rx_status: *mut mon_rx_status, mut rtap_buf: *mut i8, mut rtap_len: u32) -> u32 {
    let mut rx_user_status: *mut mon_rx_user_status = (*(rx_status)).rx_user_status;
    rtap_len = ((((rtap_len).wrapping_add((1 as u32)))) & ((!((1 as u32)))));
    if (!(!(rx_user_status).is_null())) {
        put_unaligned_le16((*(rx_status)).he_flags1, ((((((rtap_buf).wrapping_offset((rtap_len) as isize))) as *mut i8)) as *mut core::ffi::c_void));
        { let __old = rtap_len; let __nv = __old.wrapping_add((((2 as i32)) as u32)); rtap_len = __nv; __nv };
        put_unaligned_le16((*(rx_status)).he_flags2, ((((((rtap_buf).wrapping_offset((rtap_len) as isize))) as *mut i8)) as *mut core::ffi::c_void));
        { let __old = rtap_len; let __nv = __old.wrapping_add((((2 as i32)) as u32)); rtap_len = __nv; __nv };
        (*(rtap_buf).wrapping_offset((rtap_len) as isize)) = (((*((((&raw mut (*(rx_status)).he_RU)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i8);
        { let __old = rtap_len; let __nv = __old.wrapping_add((((1 as i32)) as u32)); rtap_len = __nv; __nv };
        (*(rtap_buf).wrapping_offset((rtap_len) as isize)) = (((*((((&raw mut (*(rx_status)).he_RU)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i8);
        { let __old = rtap_len; let __nv = __old.wrapping_add((((1 as i32)) as u32)); rtap_len = __nv; __nv };
        (*(rtap_buf).wrapping_offset((rtap_len) as isize)) = (((*((((&raw mut (*(rx_status)).he_RU)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i8);
        { let __old = rtap_len; let __nv = __old.wrapping_add((((1 as i32)) as u32)); rtap_len = __nv; __nv };
        (*(rtap_buf).wrapping_offset((rtap_len) as isize)) = (((*((((&raw mut (*(rx_status)).he_RU)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i8);
        { let __old = rtap_len; let __nv = __old.wrapping_add((((1 as i32)) as u32)); rtap_len = __nv; __nv };
        (*(rtap_buf).wrapping_offset((rtap_len) as isize)) = (((*((((&raw mut (*(rx_status)).he_RU)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i8);
        { let __old = rtap_len; let __nv = __old.wrapping_add((((1 as i32)) as u32)); rtap_len = __nv; __nv };
        (*(rtap_buf).wrapping_offset((rtap_len) as isize)) = (((*((((&raw mut (*(rx_status)).he_RU)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i8);
        { let __old = rtap_len; let __nv = __old.wrapping_add((((1 as i32)) as u32)); rtap_len = __nv; __nv };
        (*(rtap_buf).wrapping_offset((rtap_len) as isize)) = (((*((((&raw mut (*(rx_status)).he_RU)) as *mut u8)).wrapping_offset(((6 as i32)) as isize))) as i8);
        { let __old = rtap_len; let __nv = __old.wrapping_add((((1 as i32)) as u32)); rtap_len = __nv; __nv };
        (*(rtap_buf).wrapping_offset((rtap_len) as isize)) = (((*((((&raw mut (*(rx_status)).he_RU)) as *mut u8)).wrapping_offset(((7 as i32)) as isize))) as i8);
        { let __old = rtap_len; let __nv = __old.wrapping_add((((1 as i32)) as u32)); rtap_len = __nv; __nv };
    } else {
        put_unaligned_le16((((((((*(rx_user_status)).he_flags1) as i32)) | ((((*(rx_status)).he_flags1) as i32)))) as u16), ((((((rtap_buf).wrapping_offset((rtap_len) as isize))) as *mut i8)) as *mut core::ffi::c_void));
        { let __old = rtap_len; let __nv = __old.wrapping_add((((2 as i32)) as u32)); rtap_len = __nv; __nv };
        put_unaligned_le16((((((((*(rx_user_status)).he_flags2) as i32)) | ((((*(rx_status)).he_flags2) as i32)))) as u16), ((((((rtap_buf).wrapping_offset((rtap_len) as isize))) as *mut i8)) as *mut core::ffi::c_void));
        { let __old = rtap_len; let __nv = __old.wrapping_add((((2 as i32)) as u32)); rtap_len = __nv; __nv };
        (*(rtap_buf).wrapping_offset((rtap_len) as isize)) = (((((((*((((&raw mut (*(rx_user_status)).he_RU)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) | ((((*((((&raw mut (*(rx_status)).he_RU)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)))) as i8);
        { let __old = rtap_len; let __nv = __old.wrapping_add((((1 as i32)) as u32)); rtap_len = __nv; __nv };
        (*(rtap_buf).wrapping_offset((rtap_len) as isize)) = (((((((*((((&raw mut (*(rx_user_status)).he_RU)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) | ((((*((((&raw mut (*(rx_status)).he_RU)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)))) as i8);
        { let __old = rtap_len; let __nv = __old.wrapping_add((((1 as i32)) as u32)); rtap_len = __nv; __nv };
        (*(rtap_buf).wrapping_offset((rtap_len) as isize)) = (((((((*((((&raw mut (*(rx_user_status)).he_RU)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) | ((((*((((&raw mut (*(rx_status)).he_RU)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)))) as i8);
        { let __old = rtap_len; let __nv = __old.wrapping_add((((1 as i32)) as u32)); rtap_len = __nv; __nv };
        (*(rtap_buf).wrapping_offset((rtap_len) as isize)) = (((((((*((((&raw mut (*(rx_user_status)).he_RU)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32)) | ((((*((((&raw mut (*(rx_status)).he_RU)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32)))) as i8);
        { let __old = rtap_len; let __nv = __old.wrapping_add((((1 as i32)) as u32)); rtap_len = __nv; __nv };
        (*(rtap_buf).wrapping_offset((rtap_len) as isize)) = (((((((*((((&raw mut (*(rx_user_status)).he_RU)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32)) | ((((*((((&raw mut (*(rx_status)).he_RU)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32)))) as i8);
        { let __old = rtap_len; let __nv = __old.wrapping_add((((1 as i32)) as u32)); rtap_len = __nv; __nv };
        (*(rtap_buf).wrapping_offset((rtap_len) as isize)) = (((((((*((((&raw mut (*(rx_user_status)).he_RU)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32)) | ((((*((((&raw mut (*(rx_status)).he_RU)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32)))) as i8);
        { let __old = rtap_len; let __nv = __old.wrapping_add((((1 as i32)) as u32)); rtap_len = __nv; __nv };
        (*(rtap_buf).wrapping_offset((rtap_len) as isize)) = (((((((*((((&raw mut (*(rx_user_status)).he_RU)) as *mut u8)).wrapping_offset(((6 as i32)) as isize))) as i32)) | ((((*((((&raw mut (*(rx_status)).he_RU)) as *mut u8)).wrapping_offset(((6 as i32)) as isize))) as i32)))) as i8);
        { let __old = rtap_len; let __nv = __old.wrapping_add((((1 as i32)) as u32)); rtap_len = __nv; __nv };
        (*(rtap_buf).wrapping_offset((rtap_len) as isize)) = (((((((*((((&raw mut (*(rx_user_status)).he_RU)) as *mut u8)).wrapping_offset(((7 as i32)) as isize))) as i32)) | ((((*((((&raw mut (*(rx_status)).he_RU)) as *mut u8)).wrapping_offset(((7 as i32)) as isize))) as i32)))) as i8);
        { let __old = rtap_len; let __nv = __old.wrapping_add((((1 as i32)) as u32)); rtap_len = __nv; __nv };
        __qdf_trace_noop_ret((((56 as i32)) as u32), ((b"he_flags %x %x he-RU %x %x %x %x\0".as_ptr()) as *const u8), (((*(rx_user_status)).he_flags1) as i32), (((*(rx_user_status)).he_flags2) as i32), (((*((((&raw mut (*(rx_user_status)).he_RU)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32), (((*((((&raw mut (*(rx_user_status)).he_RU)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32), (((*((((&raw mut (*(rx_user_status)).he_RU)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32), (((*((((&raw mut (*(rx_user_status)).he_RU)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32));
    }
    return rtap_len;
}

// source line 6113
unsafe extern "C" fn qdf_nbuf_update_radiotap_he_mu_other_flags(mut rx_status: *mut mon_rx_status, mut rtap_buf: *mut i8, mut rtap_len: u32) -> u32 {
    let mut rx_user_status: *mut mon_rx_user_status = (*(rx_status)).rx_user_status;
    rtap_len = ((((rtap_len).wrapping_add((1 as u32)))) & ((!((1 as u32)))));
    if (!(!(rx_user_status).is_null())) {
        put_unaligned_le16((*(rx_status)).he_per_user_1, ((((((rtap_buf).wrapping_offset((rtap_len) as isize))) as *mut i8)) as *mut core::ffi::c_void));
        { let __old = rtap_len; let __nv = __old.wrapping_add((((2 as i32)) as u32)); rtap_len = __nv; __nv };
        put_unaligned_le16((*(rx_status)).he_per_user_2, ((((((rtap_buf).wrapping_offset((rtap_len) as isize))) as *mut i8)) as *mut core::ffi::c_void));
        { let __old = rtap_len; let __nv = __old.wrapping_add((((2 as i32)) as u32)); rtap_len = __nv; __nv };
        (*(rtap_buf).wrapping_offset((rtap_len) as isize)) = (((*(rx_status)).he_per_user_position) as i8);
        { let __old = rtap_len; let __nv = __old.wrapping_add((((1 as i32)) as u32)); rtap_len = __nv; __nv };
        (*(rtap_buf).wrapping_offset((rtap_len) as isize)) = (((*(rx_status)).he_per_user_known) as i8);
        { let __old = rtap_len; let __nv = __old.wrapping_add((((1 as i32)) as u32)); rtap_len = __nv; __nv };
    } else {
        put_unaligned_le16((((*(rx_user_status)).he_per_user_1) as u16), ((((((rtap_buf).wrapping_offset((rtap_len) as isize))) as *mut i8)) as *mut core::ffi::c_void));
        { let __old = rtap_len; let __nv = __old.wrapping_add((((2 as i32)) as u32)); rtap_len = __nv; __nv };
        put_unaligned_le16((((*(rx_user_status)).he_per_user_2) as u16), ((((((rtap_buf).wrapping_offset((rtap_len) as isize))) as *mut i8)) as *mut core::ffi::c_void));
        { let __old = rtap_len; let __nv = __old.wrapping_add((((2 as i32)) as u32)); rtap_len = __nv; __nv };
        (*(rtap_buf).wrapping_offset((rtap_len) as isize)) = (((*(rx_user_status)).he_per_user_position) as i8);
        { let __old = rtap_len; let __nv = __old.wrapping_add((((1 as i32)) as u32)); rtap_len = __nv; __nv };
        (*(rtap_buf).wrapping_offset((rtap_len) as isize)) = (((*(rx_user_status)).he_per_user_known) as i8);
        { let __old = rtap_len; let __nv = __old.wrapping_add((((1 as i32)) as u32)); rtap_len = __nv; __nv };
    }
    return rtap_len;
}

// source line 6170
unsafe extern "C" fn qdf_nbuf_update_radiotap_usig_flags(mut rx_status: *mut mon_rx_status, mut rtap_buf: *mut i8, mut rtap_len: u32, mut it_present_val: *mut u32) -> u32 {
    let mut usig: *mut ieee80211_radiotap_eht_usig = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ieee80211_radiotap_eht_usig);
    let mut tlv: *mut ieee80211_radiotap_tlv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ieee80211_radiotap_tlv);
    let mut len: u32 = 0 as u32;
    let mut usig_len: u32 = (((12u64)) as u32);
    rtap_len = ((((rtap_len).wrapping_add((3 as u32)))) & ((!((3 as u32)))));
    { let __lp = (it_present_val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((268435456 as i32)) as u32))); *__lp = __nv; __nv };
    len = (((((4u64)).wrapping_add(((((((usig_len).wrapping_add((3 as u32)))) & ((!((3 as u32)))))) as u64)))) as u32);
    tlv = ((((((rtap_buf).wrapping_offset((rtap_len) as isize))) as *mut i8)) as *mut ieee80211_radiotap_tlv);
    qdf_mem_set(((tlv) as *mut core::ffi::c_void), len, (0 as u32));
    core::ptr::write_unaligned(((&raw mut (*(tlv)).r#type)) as *mut u16, (((33 as i32)) as u16));
    core::ptr::write_unaligned(((&raw mut (*(tlv)).len)) as *mut u16, ((usig_len) as u16));
    usig = (((((&raw mut (*(tlv)).data)) as *mut u8)) as *mut ieee80211_radiotap_eht_usig);
    core::ptr::write_unaligned(((&raw mut (*(usig)).common)) as *mut u32, (*(rx_status)).usig_common);
    core::ptr::write_unaligned(((&raw mut (*(usig)).value)) as *mut u32, (*(rx_status)).usig_value);
    core::ptr::write_unaligned(((&raw mut (*(usig)).mask)) as *mut u32, (*(rx_status)).usig_mask);
    __qdf_trace_noop_ret((((56 as i32)) as u32), ((b"U-SIG data %x %x %x\0".as_ptr()) as *const u8), (*(rx_status)).usig_common, (*(rx_status)).usig_value, (*(rx_status)).usig_mask);
    return ((rtap_len).wrapping_add(len));
}

// source line 6214
unsafe extern "C" fn qdf_nbuf_update_radiotap_eht_flags(mut rx_status: *mut mon_rx_status, mut rtap_buf: *mut i8, mut rtap_len: u32, mut it_present_val: *mut u32) -> u32 {
    let mut tlv: *mut ieee80211_radiotap_tlv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ieee80211_radiotap_tlv);
    let mut eht: *mut ieee80211_radiotap_eht = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ieee80211_radiotap_eht);
    let mut len: u32 = (0 as u32);
    let mut user: u32 = 0 as u32;
    let mut eht_len: u32 = (((40u64)) as u32);
    let mut rx_user_status: *mut mon_rx_user_status = (*(rx_status)).rx_user_status;
    rtap_len = ((((rtap_len).wrapping_add((3 as u32)))) & ((!((3 as u32)))));
    { let __lp = (it_present_val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((268435456 as i32)) as u32))); *__lp = __nv; __nv };
    if !(rx_user_status).is_null() {
        { let __old = eht_len; let __nv = __old.wrapping_add((((4u64)) as u32)); eht_len = __nv; __nv };
    } else {
        { let __old = eht_len; let __nv = __old.wrapping_add((((16 as u64)) as u32)); eht_len = __nv; __nv };
    }
    len = (((((4u64)).wrapping_add(((((((eht_len).wrapping_add((3 as u32)))) & ((!((3 as u32)))))) as u64)))) as u32);
    tlv = ((((((rtap_buf).wrapping_offset((rtap_len) as isize))) as *mut i8)) as *mut ieee80211_radiotap_tlv);
    qdf_mem_set(((tlv) as *mut core::ffi::c_void), len, (0 as u32));
    core::ptr::write_unaligned(((&raw mut (*(tlv)).r#type)) as *mut u16, (((34 as i32)) as u16));
    core::ptr::write_unaligned(((&raw mut (*(tlv)).len)) as *mut u16, ((eht_len) as u16));
    eht = (((((&raw mut (*(tlv)).data)) as *mut u8)) as *mut ieee80211_radiotap_eht);
    if (!(!(rx_user_status).is_null())) {
        core::ptr::write_unaligned(((&raw mut (*(eht)).known)) as *mut u32, (*(rx_status)).eht_known);
        (*((((&raw mut (*(eht)).data)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (*((((&raw mut (*(rx_status)).eht_data)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
        (*((((&raw mut (*(eht)).data)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (*((((&raw mut (*(rx_status)).eht_data)) as *mut u32)).wrapping_offset(((1 as i32)) as isize));
    } else {
        core::ptr::write_unaligned(((&raw mut (*(eht)).known)) as *mut u32, (((*(rx_status)).eht_known) | ((*(rx_user_status)).eht_known)));
        (*((((&raw mut (*(eht)).data)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((*((((&raw mut (*(rx_status)).eht_data)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) | ((*((((&raw mut (*(rx_user_status)).eht_data)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))));
        (*((((&raw mut (*(eht)).data)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (((*((((&raw mut (*(rx_status)).eht_data)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) | ((*((((&raw mut (*(rx_user_status)).eht_data)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))));
    }
    (*((((&raw mut (*(eht)).data)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)) = (*((((&raw mut (*(rx_status)).eht_data)) as *mut u32)).wrapping_offset(((2 as i32)) as isize));
    (*((((&raw mut (*(eht)).data)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)) = (*((((&raw mut (*(rx_status)).eht_data)) as *mut u32)).wrapping_offset(((3 as i32)) as isize));
    (*((((&raw mut (*(eht)).data)) as *mut u32)).wrapping_offset(((4 as i32)) as isize)) = (*((((&raw mut (*(rx_status)).eht_data)) as *mut u32)).wrapping_offset(((4 as i32)) as isize));
    (*((((&raw mut (*(eht)).data)) as *mut u32)).wrapping_offset(((5 as i32)) as isize)) = (*((((&raw mut (*(rx_status)).eht_data)) as *mut u32)).wrapping_offset(((5 as i32)) as isize));
    if (!(!(rx_user_status).is_null())) {
        {
            user = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = user; let __nv = (__old).wrapping_add(1); user = __nv; __old }; }
                if !(((((user) < ((((*(rx_status)).num_eht_user_info_valid) as u32)))) && (((user) < ((((4 as i32)) as u32)))))) { break '__kf_loop_1; }
                (*((((&raw mut (*(eht)).user_info)) as *mut u32)).wrapping_offset((user) as isize)) = (*((((&raw mut (*(rx_status)).eht_user_info)) as *mut u32)).wrapping_offset((user) as isize));
            }
        }
        __qdf_trace_noop_ret((((56 as i32)) as u32), ((b"EHT data %x %x %x %x %x %x %x\0".as_ptr()) as *const u8), (*(rx_status)).eht_known, (*((((&raw mut (*(rx_status)).eht_data)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (*(rx_status)).eht_data)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut (*(rx_status)).eht_data)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)), (*((((&raw mut (*(rx_status)).eht_data)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)), (*((((&raw mut (*(rx_status)).eht_data)) as *mut u32)).wrapping_offset(((4 as i32)) as isize)), (*((((&raw mut (*(rx_status)).eht_data)) as *mut u32)).wrapping_offset(((5 as i32)) as isize)));
    } else {
        (*((((&raw mut (*(eht)).user_info)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (*(rx_user_status)).eht_user_info;
        __qdf_trace_noop_ret((((56 as i32)) as u32), ((b"EHT data %x %x %x %x %x %x %x\0".as_ptr()) as *const u8), (((*(rx_status)).eht_known) | ((*(rx_user_status)).eht_known)), (((*((((&raw mut (*(rx_status)).eht_data)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) | ((*((((&raw mut (*(rx_user_status)).eht_data)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)))), (((*((((&raw mut (*(rx_status)).eht_data)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) | ((*((((&raw mut (*(rx_user_status)).eht_data)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)))), (*((((&raw mut (*(rx_status)).eht_data)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)), (*((((&raw mut (*(rx_status)).eht_data)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)), (*((((&raw mut (*(rx_status)).eht_data)) as *mut u32)).wrapping_offset(((4 as i32)) as isize)), (*((((&raw mut (*(rx_status)).eht_data)) as *mut u32)).wrapping_offset(((5 as i32)) as isize)));
    }
    return ((len).wrapping_add(rtap_len));
}

// source line 6289
unsafe extern "C" fn qdf_nbuf_update_radiotap_ampdu_flags(mut rx_status: *mut mon_rx_status, mut rtap_buf: *mut u8, mut rtap_len: u32) -> u32 {
    let mut ampdu_reference_num: u32 = (((*(rx_status)).ppdu_id) as u32);
    let mut ampdu_flags: u16 = (0 as u16);
    let mut ampdu_reserved_flags: u16 = (0 as u16);
    rtap_len = ((((rtap_len).wrapping_add((3 as u32)))) & ((!((3 as u32)))));
    put_unaligned_le32(ampdu_reference_num, ((((((rtap_buf).wrapping_offset((rtap_len) as isize))) as *mut u8)) as *mut core::ffi::c_void));
    { let __old = rtap_len; let __nv = __old.wrapping_add((((4 as i32)) as u32)); rtap_len = __nv; __nv };
    put_unaligned_le16(ampdu_flags, ((((((rtap_buf).wrapping_offset((rtap_len) as isize))) as *mut u8)) as *mut core::ffi::c_void));
    { let __old = rtap_len; let __nv = __old.wrapping_add((((2 as i32)) as u32)); rtap_len = __nv; __nv };
    put_unaligned_le16(ampdu_reserved_flags, ((((((rtap_buf).wrapping_offset((rtap_len) as isize))) as *mut u8)) as *mut core::ffi::c_void));
    { let __old = rtap_len; let __nv = __old.wrapping_add((((2 as i32)) as u32)); rtap_len = __nv; __nv };
    return rtap_len;
}

// source line 6338
unsafe extern "C" fn qdf_nbuf_update_radiotap_tx_flags(mut rx_status: *mut mon_rx_status, mut rtap_buf: *mut u8, mut rtap_len: u32) -> u32 {
    let mut tx_flags: u16 = (0 as u16);
    rtap_len = ((((rtap_len).wrapping_add((1 as u32)))) & ((!((1 as u32)))));
    match ((((mon_rx_status::__bf_get_tx_status(((rx_status) as *const mon_rx_status))) as i32)) as i128) {
        1 => '__kf_sw_1: {
            { let __old = tx_flags; let __nv = (__old | ((((1 as i32)) as u16))); tx_flags = __nv; __nv };
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            { let __old = tx_flags; let __nv = (__old | ((((8 as i32)) as u16))); tx_flags = __nv; __nv };
            break '__kf_sw_1;
        },
        _ => {}
    }
    put_unaligned_le16(tx_flags, ((((((rtap_buf).wrapping_offset((rtap_len) as isize))) as *mut u8)) as *mut core::ffi::c_void));
    { let __old = rtap_len; let __nv = __old.wrapping_add((((2 as i32)) as u32)); rtap_len = __nv; __nv };
    return rtap_len;
}

// source line 6365
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_nbuf_update_radiotap(mut rx_status: *mut mon_rx_status, mut nbuf: *mut sk_buff, mut headroom_sz: u32) -> u32 {
    let mut rtap_buf: [u8; 257] = { let mut __init: [u8; 257] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut rthdr: *mut ieee80211_radiotap_header = (((((&raw mut (rtap_buf))) as *mut u8)) as *mut ieee80211_radiotap_header);
    let mut rtap_hdr_len: u32 = (((8u64)) as u32);
    let mut rtap_len: u32 = rtap_hdr_len;
    let mut length: u8 = ((rtap_len) as u8);
    let mut radiotap_vendor_ns_ath: *mut qdf_radiotap_vendor_ns_ath = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_radiotap_vendor_ns_ath);
    let mut rtap_ext2: *mut qdf_radiotap_ext2 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_radiotap_ext2);
    let mut rx_user_status: *mut mon_rx_user_status = (*(rx_status)).rx_user_status;
    let mut it_present: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut it_present_val: u32 = 0 as u32;
    let mut radiotap_ext1_hdr_present: bool = ((0 as i32)) != 0;
    it_present = (((&raw mut (*(rthdr)).it_present)) as *mut u32);
    if (((((((((mon_rx_status::__bf_get_add_rtap_ext(((rx_status) as *const mon_rx_status))) as i32)) != 0) || ((((mon_rx_status::__bf_get_add_rtap_ext2(((rx_status) as *const mon_rx_status))) as i32)) != 0))) || ((((mon_rx_status::__bf_get_usig_flags(((rx_status) as *const mon_rx_status))) as i32)) != 0))) || ((((mon_rx_status::__bf_get_eht_flags(((rx_status) as *const mon_rx_status))) as i32)) != 0)) {
        { let __old = rtap_hdr_len; let __nv = __old.wrapping_add((((8 as u64)) as u32)); rtap_hdr_len = __nv; __nv };
        rtap_len = rtap_hdr_len;
        radiotap_ext1_hdr_present = ((1 as i32)) != 0;
    }
    length = ((rtap_len) as u8);
    it_present_val = (((1 as i32)) as u32);
    put_unaligned_le64((*(rx_status)).tsft, (((((((((&raw mut (rtap_buf))) as *mut u8)).wrapping_offset((rtap_len) as isize))) as *mut u8)) as *mut core::ffi::c_void));
    { let __old = rtap_len; let __nv = __old.wrapping_add((((8 as i32)) as u32)); rtap_len = __nv; __nv };
    { let __old = it_present_val; let __nv = (__old | ((((2 as i32)) as u32))); it_present_val = __nv; __nv };
    if (mon_rx_status::__bf_get_rs_fcs_err(((rx_status) as *const mon_rx_status))) != 0 {
        { let __lp = ((&raw mut (*(rx_status)).rtap_flags)) as *mut u8; let __old = *__lp; let __nv = (__old | ((((64 as i32)) as u8))); *__lp = __nv; __nv };
    }
    if (*(rx_status)).mon_fcs_cap {
        { let __lp = ((&raw mut (*(rx_status)).rtap_flags)) as *mut u8; let __old = *__lp; let __nv = (__old | ((((16 as i32)) as u8))); *__lp = __nv; __nv };
    }
    (*((((&raw mut (rtap_buf))) as *mut u8)).wrapping_offset((rtap_len) as isize)) = (*(rx_status)).rtap_flags;
    { let __old = rtap_len; let __nv = __old.wrapping_add((((1 as i32)) as u32)); rtap_len = __nv; __nv };
    if (((((((((!((mon_rx_status::__bf_get_ht_flags(((rx_status) as *const mon_rx_status))) != 0))) && ((!((mon_rx_status::__bf_get_vht_flags(((rx_status) as *const mon_rx_status))) != 0))))) && ((!((mon_rx_status::__bf_get_he_flags(((rx_status) as *const mon_rx_status))) != 0))))) && ((!((mon_rx_status::__bf_get_eht_flags(((rx_status) as *const mon_rx_status))) != 0))))) && (((((*(rx_status)).rate) as i32)) != 0)) {
        { let __old = it_present_val; let __nv = (__old | ((((4 as i32)) as u32))); it_present_val = __nv; __nv };
        (*((((&raw mut (rtap_buf))) as *mut u8)).wrapping_offset((rtap_len) as isize)) = (*(rx_status)).rate;
    } else {
        (*((((&raw mut (rtap_buf))) as *mut u8)).wrapping_offset((rtap_len) as isize)) = (0 as u8);
    }
    { let __old = rtap_len; let __nv = __old.wrapping_add((((1 as i32)) as u32)); rtap_len = __nv; __nv };
    { let __old = it_present_val; let __nv = (__old | ((((8 as i32)) as u32))); it_present_val = __nv; __nv };
    put_unaligned_le16((((*(rx_status)).chan_freq) as u16), (((((((((&raw mut (rtap_buf))) as *mut u8)).wrapping_offset((rtap_len) as isize))) as *mut u8)) as *mut core::ffi::c_void));
    { let __old = rtap_len; let __nv = __old.wrapping_add((((2 as i32)) as u32)); rtap_len = __nv; __nv };
    if (((*(rx_status)).chan_freq) > ((((5150 as i32)) as u32))) {
        (*(rx_status)).chan_flags = (((256 as i32)) as u16);
    } else {
        (*(rx_status)).chan_flags = (((128 as i32)) as u16);
    }
    if (mon_rx_status::__bf_get_cck_flag(((rx_status) as *const mon_rx_status))) != 0 {
        { let __lp = ((&raw mut (*(rx_status)).chan_flags)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((32 as i32)) as u16))); *__lp = __nv; __nv };
    }
    if (mon_rx_status::__bf_get_ofdm_flag(((rx_status) as *const mon_rx_status))) != 0 {
        { let __lp = ((&raw mut (*(rx_status)).chan_flags)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((64 as i32)) as u16))); *__lp = __nv; __nv };
    }
    put_unaligned_le16((*(rx_status)).chan_flags, (((((((((&raw mut (rtap_buf))) as *mut u8)).wrapping_offset((rtap_len) as isize))) as *mut u8)) as *mut core::ffi::c_void));
    { let __old = rtap_len; let __nv = __old.wrapping_add((((2 as i32)) as u32)); rtap_len = __nv; __nv };
    { let __old = it_present_val; let __nv = (__old | ((((32 as i32)) as u32))); it_present_val = __nv; __nv };
    (*((((&raw mut (rtap_buf))) as *mut u8)).wrapping_offset((rtap_len) as isize)) = (((*(rx_status)).rssi_comb) as u8);
    { let __old = rtap_len; let __nv = __old.wrapping_add((((1 as i32)) as u32)); rtap_len = __nv; __nv };
    { let __old = it_present_val; let __nv = (__old | ((((64 as i32)) as u32))); it_present_val = __nv; __nv };
    (*((((&raw mut (rtap_buf))) as *mut u8)).wrapping_offset((rtap_len) as isize)) = (((*(rx_status)).chan_noise_floor) as u8);
    { let __old = rtap_len; let __nv = __old.wrapping_add((((1 as i32)) as u32)); rtap_len = __nv; __nv };
    { let __old = it_present_val; let __nv = (__old | ((((2048 as i32)) as u32))); it_present_val = __nv; __nv };
    (*((((&raw mut (rtap_buf))) as *mut u8)).wrapping_offset((rtap_len) as isize)) = ((mon_rx_status::__bf_get_nr_ant(((rx_status) as *const mon_rx_status))) as u8);
    { let __old = rtap_len; let __nv = __old.wrapping_add((((1 as i32)) as u32)); rtap_len = __nv; __nv };
    if ((((rtap_len).wrapping_sub(((length) as u32)))) > ((((17 as i32)) as u32))) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: length is greater than RADIOTAP_FIXED_HEADER_LEN\0".as_ptr()) as *const u8), ((b"qdf_nbuf_update_radiotap\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    if (mon_rx_status::__bf_get_add_rtap_ext(((rx_status) as *const mon_rx_status))) != 0 {
        { let __old = it_present_val; let __nv = (__old | ((((32768 as i32)) as u32))); it_present_val = __nv; __nv };
        rtap_len = qdf_nbuf_update_radiotap_tx_flags(rx_status, (((&raw mut (rtap_buf))) as *mut u8), rtap_len);
        if ((((rtap_len).wrapping_sub(((length) as u32)))) > ((((3 as i32)) as u32))) {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: length is greater than RADIOTAP_TX_FLAGS_LEN\0".as_ptr()) as *const u8), ((b"qdf_nbuf_update_radiotap\0".as_ptr()) as *const u8));
            return (0 as u32);
        }
    }
    if (mon_rx_status::__bf_get_ht_flags(((rx_status) as *const mon_rx_status))) != 0 {
        length = ((rtap_len) as u8);
        { let __old = it_present_val; let __nv = (__old | ((((524288 as i32)) as u32))); it_present_val = __nv; __nv };
        (*((((&raw mut (rtap_buf))) as *mut u8)).wrapping_offset((rtap_len) as isize)) = (((7 as i32)) as u8);
        { let __old = rtap_len; let __nv = __old.wrapping_add((((1 as i32)) as u32)); rtap_len = __nv; __nv };
        if (mon_rx_status::__bf_get_sgi(((rx_status) as *const mon_rx_status))) != 0 {
            { let __lp = ((((((&raw mut (rtap_buf))) as *mut u8)).wrapping_offset((rtap_len) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old | ((((4 as i32)) as u8))); *__lp = __nv; __nv };
        }
        if (mon_rx_status::__bf_get_bw(((rx_status) as *const mon_rx_status))) != 0 {
            { let __lp = ((((((&raw mut (rtap_buf))) as *mut u8)).wrapping_offset((rtap_len) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u8))); *__lp = __nv; __nv };
        } else {
            { let __lp = ((((((&raw mut (rtap_buf))) as *mut u8)).wrapping_offset((rtap_len) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old | ((0 as u8))); *__lp = __nv; __nv };
        }
        { let __old = rtap_len; let __nv = __old.wrapping_add((((1 as i32)) as u32)); rtap_len = __nv; __nv };
        (*((((&raw mut (rtap_buf))) as *mut u8)).wrapping_offset((rtap_len) as isize)) = (*(rx_status)).ht_mcs;
        { let __old = rtap_len; let __nv = __old.wrapping_add((((1 as i32)) as u32)); rtap_len = __nv; __nv };
        if ((((rtap_len).wrapping_sub(((length) as u32)))) > ((((3 as i32)) as u32))) {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: length is greater than RADIOTAP_HT_FLAGS_LEN\0".as_ptr()) as *const u8), ((b"qdf_nbuf_update_radiotap\0".as_ptr()) as *const u8));
            return (0 as u32);
        }
    }
    if ((((((*(rx_status)).rs_flags) as i32)) & ((1 as i32)))) != 0 {
        { let __old = it_present_val; let __nv = (__old | ((((1048576 as i32)) as u32))); it_present_val = __nv; __nv };
        rtap_len = qdf_nbuf_update_radiotap_ampdu_flags(rx_status, (((&raw mut (rtap_buf))) as *mut u8), rtap_len);
    }
    if (mon_rx_status::__bf_get_vht_flags(((rx_status) as *const mon_rx_status))) != 0 {
        length = ((rtap_len) as u8);
        { let __old = it_present_val; let __nv = (__old | ((((2097152 as i32)) as u32))); it_present_val = __nv; __nv };
        rtap_len = qdf_nbuf_update_radiotap_vht_flags(rx_status, (((((&raw mut (rtap_buf))) as *mut u8)) as *mut i8), rtap_len);
        if ((((rtap_len).wrapping_sub(((length) as u32)))) > ((((13 as i32)) as u32))) {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: length is greater than RADIOTAP_VHT_FLAGS_LEN\0".as_ptr()) as *const u8), ((b"qdf_nbuf_update_radiotap\0".as_ptr()) as *const u8));
            return (0 as u32);
        }
    }
    if (mon_rx_status::__bf_get_he_flags(((rx_status) as *const mon_rx_status))) != 0 {
        length = ((rtap_len) as u8);
        { let __old = it_present_val; let __nv = (__old | ((((8388608 as i32)) as u32))); it_present_val = __nv; __nv };
        rtap_len = qdf_nbuf_update_radiotap_he_flags(rx_status, (((((&raw mut (rtap_buf))) as *mut u8)) as *mut i8), rtap_len);
        if ((((rtap_len).wrapping_sub(((length) as u32)))) > ((((13 as i32)) as u32))) {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: length is greater than RADIOTAP_HE_FLAGS_LEN\0".as_ptr()) as *const u8), ((b"qdf_nbuf_update_radiotap\0".as_ptr()) as *const u8));
            return (0 as u32);
        }
    }
    if (mon_rx_status::__bf_get_he_mu_flags(((rx_status) as *const mon_rx_status))) != 0 {
        length = ((rtap_len) as u8);
        { let __old = it_present_val; let __nv = (__old | ((((16777216 as i32)) as u32))); it_present_val = __nv; __nv };
        rtap_len = qdf_nbuf_update_radiotap_he_mu_flags(rx_status, (((((&raw mut (rtap_buf))) as *mut u8)) as *mut i8), rtap_len);
        if ((((rtap_len).wrapping_sub(((length) as u32)))) > ((((13 as i32)) as u32))) {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: length is greater than RADIOTAP_HE_MU_FLAGS_LEN\0".as_ptr()) as *const u8), ((b"qdf_nbuf_update_radiotap\0".as_ptr()) as *const u8));
            return (0 as u32);
        }
    }
    if ((*(rx_status)).he_mu_other_flags) != 0 {
        length = ((rtap_len) as u8);
        { let __old = it_present_val; let __nv = (__old | ((((33554432 as i32)) as u32))); it_present_val = __nv; __nv };
        rtap_len = qdf_nbuf_update_radiotap_he_mu_other_flags(rx_status, (((((&raw mut (rtap_buf))) as *mut u8)) as *mut i8), rtap_len);
        if ((((rtap_len).wrapping_sub(((length) as u32)))) > ((((19 as i32)) as u32))) {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: length is greater than RADIOTAP_HE_MU_OTHER_FLAGS_LEN\0".as_ptr()) as *const u8), ((b"qdf_nbuf_update_radiotap\0".as_ptr()) as *const u8));
            return (0 as u32);
        }
    }
    rtap_len = ((((rtap_len).wrapping_add((1 as u32)))) & ((!((1 as u32)))));
    { let __old = it_present_val; let __nv = (__old | ((((1073741824 as i32)) as u32))); it_present_val = __nv; __nv };
    radiotap_vendor_ns_ath = ((((((&raw mut (rtap_buf))) as *mut u8)).wrapping_offset((rtap_len) as isize)) as *mut qdf_radiotap_vendor_ns_ath);
    qdf_mem_copy((((((&raw mut (*(((&raw mut (*(radiotap_vendor_ns_ath)).hdr)) as *mut qdf_radiotap_vendor_ns)).oui)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (ATH_OUI))) as *mut u8)) as *const core::ffi::c_void), (((3u64)) as u32));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(radiotap_vendor_ns_ath)).hdr)) as *mut qdf_radiotap_vendor_ns)).selector)) as *mut u8, (0 as u8));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(radiotap_vendor_ns_ath)).hdr)) as *mut qdf_radiotap_vendor_ns)).skip_length)) as *mut u16, (((16 as u64)) as u16));
    core::ptr::write_unaligned(((&raw mut (*(radiotap_vendor_ns_ath)).device_id)) as *mut u32, (((*(rx_status)).device_id) as u32));
    core::ptr::write_unaligned(((&raw mut (*(radiotap_vendor_ns_ath)).lsig)) as *mut u32, (*(rx_status)).l_sig_a_info);
    core::ptr::write_unaligned(((&raw mut (*(radiotap_vendor_ns_ath)).lsig_b)) as *mut u32, (*(rx_status)).l_sig_b_info);
    core::ptr::write_unaligned(((&raw mut (*(radiotap_vendor_ns_ath)).ppdu_start_timestamp)) as *mut u32, (*(rx_status)).ppdu_timestamp);
    { let __old = rtap_len; let __nv = __old.wrapping_add((((22u64)) as u32)); rtap_len = __nv; __nv };
    if radiotap_ext1_hdr_present {
        { let __old = it_present_val; let __nv = (__old | (((((-2147483648i128) as i32)) as u32))); it_present_val = __nv; __nv };
        put_unaligned_le32(it_present_val, ((it_present) as *mut core::ffi::c_void));
        it_present_val = (0 as u32);
        { let __old = it_present; let __nv = (__old).wrapping_offset(1); it_present = __nv; __old };
    }
    if (mon_rx_status::__bf_get_add_rtap_ext(((rx_status) as *const mon_rx_status))) != 0 {
        { let __old = it_present_val; let __nv = (__old | ((((1 as i32)) as u32))); it_present_val = __nv; __nv };
        { let __old = it_present_val; let __nv = (__old | ((((2 as i32)) as u32))); it_present_val = __nv; __nv };
        (*((((&raw mut (rtap_buf))) as *mut u8)).wrapping_offset((rtap_len) as isize)) = ((mon_rx_status::__bf_get_tx_status(((rx_status) as *const mon_rx_status))) as u8);
        { let __old = rtap_len; let __nv = __old.wrapping_add((((1 as i32)) as u32)); rtap_len = __nv; __nv };
        (*((((&raw mut (rtap_buf))) as *mut u8)).wrapping_offset((rtap_len) as isize)) = (*(rx_status)).tx_retry_cnt;
        { let __old = rtap_len; let __nv = __old.wrapping_add((((1 as i32)) as u32)); rtap_len = __nv; __nv };
    }
    if (mon_rx_status::__bf_get_add_rtap_ext2(((rx_status) as *const mon_rx_status))) != 0 {
        { let __old = it_present_val; let __nv = (__old | ((((4 as i32)) as u32))); it_present_val = __nv; __nv };
        rtap_ext2 = ((((((&raw mut (rtap_buf))) as *mut u8)).wrapping_offset((rtap_len) as isize)) as *mut qdf_radiotap_ext2);
        core::ptr::write_unaligned(((&raw mut (*(rtap_ext2)).ppdu_id)) as *mut u32, (((*(rx_status)).ppdu_id) as u32));
        core::ptr::write_unaligned(((&raw mut (*(rtap_ext2)).prev_ppdu_id)) as *mut u32, (((*(rx_status)).prev_ppdu_id) as u32));
        if (!(!(rx_user_status).is_null())) {
            qdf_radiotap_ext2::__bf_set_tid(((rtap_ext2) as *mut qdf_radiotap_ext2), ((mon_rx_status::__bf_get_tid(((rx_status) as *const mon_rx_status))) as u16));
            core::ptr::write_unaligned(((&raw mut (*(rtap_ext2)).start_seq)) as *mut u16, (*(rx_status)).start_seq);
            qdf_mem_copy((((((&raw mut (*(rtap_ext2)).ba_bitmap)) as *mut u32)) as *mut core::ffi::c_void), (((((&raw mut (*(rx_status)).ba_bitmap)) as *mut u32)) as *const core::ffi::c_void), (((32 as u64)) as u32));
        } else {
            let mut ba_bitmap_sz: u8 = (((*(rx_user_status)).ba_bitmap_sz) as u8);
            ba_bitmap_sz = (((if (((ba_bitmap_sz) as i32)) != 0 { ((ba_bitmap_sz) as i32) } else { (8 as i32) })) as u8);
            qdf_radiotap_ext2::__bf_set_tid(((rtap_ext2) as *mut qdf_radiotap_ext2), ((mon_rx_user_status::__bf_get_tid(((rx_user_status) as *const mon_rx_user_status))) as u16));
            core::ptr::write_unaligned(((&raw mut (*(rtap_ext2)).start_seq)) as *mut u16, (*(rx_user_status)).start_seq);
            qdf_mem_copy((((((&raw mut (*(rtap_ext2)).ba_bitmap)) as *mut u32)) as *mut core::ffi::c_void), (((((&raw mut (*(rx_user_status)).ba_bitmap)) as *mut u32)) as *const core::ffi::c_void), ((((((ba_bitmap_sz) as u64)).wrapping_mul((4u64)))) as u32));
        }
        { let __old = rtap_len; let __nv = __old.wrapping_add((((44u64)) as u32)); rtap_len = __nv; __nv };
    }
    if (mon_rx_status::__bf_get_usig_flags(((rx_status) as *const mon_rx_status))) != 0 {
        length = ((rtap_len) as u8);
        rtap_len = qdf_nbuf_update_radiotap_usig_flags(rx_status, (((((&raw mut (rtap_buf))) as *mut u8)) as *mut i8), rtap_len, (((&raw mut (it_present_val))) as *mut u32));
        if ((((rtap_len).wrapping_sub(((length) as u32)))) > ((((19 as i32)) as u32))) {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: length is greater than RADIOTAP_U_SIG_FLAGS_LEN\0".as_ptr()) as *const u8), ((b"qdf_nbuf_update_radiotap\0".as_ptr()) as *const u8));
            return (0 as u32);
        }
    }
    if (mon_rx_status::__bf_get_eht_flags(((rx_status) as *const mon_rx_status))) != 0 {
        length = ((rtap_len) as u8);
        rtap_len = qdf_nbuf_update_radiotap_eht_flags(rx_status, (((((&raw mut (rtap_buf))) as *mut u8)) as *mut i8), rtap_len, (((&raw mut (it_present_val))) as *mut u32));
        if ((((rtap_len).wrapping_sub(((length) as u32)))) > ((((63 as i32)) as u32))) {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: length is greater than RADIOTAP_EHT_FLAGS_LEN\0".as_ptr()) as *const u8), ((b"qdf_nbuf_update_radiotap\0".as_ptr()) as *const u8));
            return (0 as u32);
        }
    }
    put_unaligned_le32(it_present_val, ((it_present) as *mut core::ffi::c_void));
    core::ptr::write_unaligned(((&raw mut (*(rthdr)).it_len)) as *mut u16, ((rtap_len) as u16));
    if ((headroom_sz) < (rtap_len)) {
        __qdf_trace_noop((((56 as i32)) as u32), ((b"DEBUG: Not enough space to update radiotap\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    qdf_nbuf_push_head(nbuf, ((rtap_len) as u64));
    qdf_mem_copy(((qdf_nbuf_data(nbuf)) as *mut core::ffi::c_void), (((((&raw mut (rtap_buf))) as *mut u8)) as *const core::ffi::c_void), rtap_len);
    return rtap_len;
}

// source line 6681
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_nbuf_get_radiotap_len(mut nbuf: *mut sk_buff) -> u16 {
    return ieee80211_get_radiotap_len(((qdf_nbuf_data(nbuf)) as *const u8));
}

// source line 6686
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_nbuf_ieee80211_get_dest_mac(mut nbuf: *mut sk_buff) -> *mut u8 {
    return ieee80211_get_DA(((qdf_nbuf_data(nbuf)) as *mut ieee80211_hdr));
}

// source line 6725
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_reg_free_cb(mut cb_func_ptr: Option<unsafe extern "C" fn(*mut sk_buff)>) {
    nbuf_free_cb = cb_func_ptr;
}

// source line 6732
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_nbuf_classify_pkt(mut skb: *mut sk_buff) {
    let mut eh: *mut ethhdr = (((*(skb)).data) as *mut ethhdr);
    if is_broadcast_ether_addr(((((eh) as *mut u8)) as *const u8)) {
        __anon_rec_a55ed686e158::__bf_set_is_bcast((((&raw mut (((*((((((&raw mut (*(skb)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).tx).trace)) as *mut __anon_rec_a55ed686e158), (((1 as i32)) as u8));
    } else {
        if is_multicast_ether_addr(((((eh) as *mut u8)) as *const u8)) {
            __anon_rec_a55ed686e158::__bf_set_is_mcast((((&raw mut (((*((((((&raw mut (*(skb)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).tx).trace)) as *mut __anon_rec_a55ed686e158), (((1 as i32)) as u8));
        }
    }
    if qdf_nbuf_is_ipv4_arp_pkt(skb) {
        __anon_rec_a55ed686e158::__bf_set_packet_type((((&raw mut (((*((((((&raw mut (*(skb)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).tx).trace)) as *mut __anon_rec_a55ed686e158), (((2 as i32)) as u8));
    } else {
        if qdf_nbuf_is_ipv4_dhcp_pkt(skb) {
            __anon_rec_a55ed686e158::__bf_set_packet_type((((&raw mut (((*((((((&raw mut (*(skb)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).tx).trace)) as *mut __anon_rec_a55ed686e158), (((4 as i32)) as u8));
        } else {
            if qdf_nbuf_is_ipv4_eapol_pkt(skb) {
                __anon_rec_a55ed686e158::__bf_set_packet_type((((&raw mut (((*((((((&raw mut (*(skb)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).tx).trace)) as *mut __anon_rec_a55ed686e158), (((1 as i32)) as u8));
            } else {
                if qdf_nbuf_is_ipv4_wapi_pkt(skb) {
                    __anon_rec_a55ed686e158::__bf_set_packet_type((((&raw mut (((*((((((&raw mut (*(skb)).cb)) as *mut u8)) as *mut qdf_nbuf_cb))).u).tx).trace)) as *mut __anon_rec_a55ed686e158), (((3 as i32)) as u8));
                }
            }
        }
    }
}

// source line 6757
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_init(mut nbuf: *mut sk_buff) {
    refcount_set((((&raw mut (*(nbuf)).users)) as *mut refcount_struct), (1 as i32));
    (*(nbuf)).data = ((*(nbuf)).head).wrapping_offset(({ let mut __UNIQUE_ID_x__1270: i32 = (32 as i32);
let mut __UNIQUE_ID_y__1271: i32 = (64 as i32);
{
    {
    }
}
(if ((__UNIQUE_ID_x__1270) > (__UNIQUE_ID_y__1271)) { __UNIQUE_ID_x__1270 } else { __UNIQUE_ID_y__1271 }) }) as isize);
    skb_reset_tail_pointer(nbuf);
}

// source line 6789
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_move_frag_page_offset(mut nbuf: *mut sk_buff, mut idx: u8, mut offset: i32) -> u32 {
    let mut frag_offset: u32 = 0 as u32;
    let mut frag: *mut skb_frag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut skb_frag);
    if core::hint::unlikely(((((idx) as u64)) >= (__qdf_nbuf_get_nr_frags(nbuf)))) {
        return (((16 as i32)) as u32);
    }
    frag = (((((((&raw mut (*(((skb_end_pointer(((nbuf) as *const sk_buff))) as *mut skb_shared_info))).frags)) as *mut skb_frag)).wrapping_offset((idx) as isize))) as *mut skb_frag);
    frag_offset = skb_frag_off(((frag) as *const skb_frag));
    { let __old = frag_offset; let __nv = __old.wrapping_add(((offset) as u32)); frag_offset = __nv; __nv };
    skb_frag_off_set(frag, frag_offset);
    __qdf_nbuf_trim_add_frag_size(nbuf, idx, (offset).wrapping_neg(), (0 as u32));
    return (0 as u32);
}

// source line 6833
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_remove_frag(mut nbuf: *mut sk_buff, mut idx: u16, mut truesize: u16) {
    let mut page: *mut page = (core::ptr::null_mut::<core::ffi::c_void>() as *mut page);
    let mut frag_len: u16 = 0 as u16;
    page = skb_frag_page((((((((((&raw mut (*(((skb_end_pointer(((nbuf) as *const sk_buff))) as *mut skb_shared_info))).frags)) as *mut skb_frag)).wrapping_offset((idx) as isize))) as *mut skb_frag)) as *const skb_frag));
    if core::hint::unlikely((!(!(page).is_null()))) {
        return;
    }
    frag_len = ((qdf_nbuf_get_frag_size_by_idx(nbuf, ((idx) as u8))) as u16);
    put_page(page);
    { let __lp = ((&raw mut (*(nbuf)).len)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_sub(((frag_len) as u32)); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(nbuf)).data_len)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_sub(((frag_len) as u32)); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(nbuf)).truesize)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_sub(((truesize) as u32)); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(((skb_end_pointer(((nbuf) as *const sk_buff))) as *mut skb_shared_info))).nr_frags)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
}

// source line 6855
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __qdf_nbuf_add_rx_frag(mut buf: *mut core::ffi::c_void, mut nbuf: *mut sk_buff, mut offset: i32, mut frag_len: i32, mut truesize: u32, mut take_frag_ref: bool) {
    let mut page: *mut page = (core::ptr::null_mut::<core::ffi::c_void>() as *mut page);
    let mut frag_offset: i32 = 0 as i32;
    let mut nr_frag: u8 = ((__qdf_nbuf_get_nr_frags(nbuf)) as u8);
    {
        if core::hint::unlikely((!(((((nr_frag) as i32)) < ((17 as i32)))))) {
            { {
}
_printk(((b"\x013Assertion failed! %s:%s %s:%d\n\0".as_ptr()) as *const u8), ((b"nr_frag < 17\0".as_ptr()) as *mut u8), ((b"__qdf_nbuf_add_rx_frag\0".as_ptr()) as *const u8), ((b"cmn/qdf/linux/src/qdf_nbuf.c\0".as_ptr()) as *mut u8), (6864 as i32)) };
            dump_stack();
            {
                {
                }
            }
        }
    }
    page = virt_to_head_page(((buf) as *const core::ffi::c_void));
    frag_offset = (((((((buf) as usize as isize).wrapping_sub((lowmem_page_address(((page) as *const page))) as usize as isize))) as i64)) as i32);
    skb_add_rx_frag(nbuf, ((nr_frag) as i32), page, ((frag_offset).wrapping_add(offset)), frag_len, truesize);
    if core::hint::unlikely(take_frag_ref) {
        qdf_frag_count_inc((((1 as i32)) as u32));
        skb_frag_ref(nbuf, ((nr_frag) as i32));
    }
}

// source line 7080
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_get_nbuf_valid_frag(mut nbuf: *mut sk_buff) -> *mut sk_buff {
    let mut last_nbuf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut num_frags: u32 = 0 as u32;
    if core::hint::unlikely((!(!(nbuf).is_null()))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    }
    num_frags = qdf_nbuf_get_nr_frags(nbuf);
    if ((num_frags) < ((((17 as i32)) as u32))) {
        return nbuf;
    }
    if (!(__qdf_nbuf_has_fraglist(nbuf))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    }
    last_nbuf = __qdf_nbuf_get_last_frag_list_nbuf(nbuf);
    if core::hint::unlikely((!(!(last_nbuf).is_null()))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    }
    num_frags = qdf_nbuf_get_nr_frags(last_nbuf);
    if ((num_frags) < ((((17 as i32)) as u32))) {
        return last_nbuf;
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
}

// source line 7111
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_nbuf_add_frag_debug(mut osdev: *mut __qdf_device, mut buf: *mut core::ffi::c_void, mut nbuf: *mut sk_buff, mut offset: i32, mut frag_len: i32, mut truesize: u32, mut take_frag_ref: bool, mut minsize: u32, mut func: *const u8, mut line: u32) -> u32 {
    let mut cur_nbuf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut this_nbuf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    cur_nbuf = nbuf;
    this_nbuf = nbuf;
    if core::hint::unlikely((((!((frag_len) != 0))) || ((!(!(buf).is_null()))))) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s : %d frag[ buf[%pK] len[%d]] not valid\n\0".as_ptr()) as *const u8), func, line, buf, frag_len);
        return (((4 as i32)) as u32);
    }
    this_nbuf = qdf_get_nbuf_valid_frag(this_nbuf);
    if !(this_nbuf).is_null() {
        cur_nbuf = this_nbuf;
    } else {
        this_nbuf = qdf_nbuf_alloc_fl(osdev, ((minsize) as u64), ((minsize) as i32), (4 as i32), (0 as i32), ((b"qdf_nbuf_add_frag_debug\0".as_ptr()) as *const u8), (((7136 as i32)) as u32));
        if core::hint::unlikely((!(!(this_nbuf).is_null()))) {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s : %d no memory to allocate\n\0".as_ptr()) as *const u8), func, line);
            return (((2 as i32)) as u32);
        }
    }
    qdf_nbuf_add_rx_frag(buf, this_nbuf, offset, frag_len, truesize, take_frag_ref);
    if ((this_nbuf) != (cur_nbuf)) {
        qdf_nbuf_append_ext_list(nbuf, this_nbuf, qdf_nbuf_len(this_nbuf));
    }
    return (0 as u32);
}

