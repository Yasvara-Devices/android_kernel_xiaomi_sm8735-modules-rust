/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c5::wlan_dp_txrx */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/dp/core/inc/wlan_dp_priv.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/dp/core/inc/wlan_dp_main.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/dp/core/inc/wlan_dp_txrx.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/inc/cdp_txrx_peer_ops.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/inc/cdp_txrx_flow_ctrl_v2.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/dp/core/src/wlan_dp_fisa_rx.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/nan/dispatcher/inc/wlan_nan_api_i.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/connection_mgr/dispatcher/inc/wlan_cm_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/cds/inc/cds_utils.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/dp/core/src/wlan_dp_bus_bandwidth.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/tdls/dispatcher/inc/wlan_tdls_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_net_stats.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/dp/core/inc/wlan_dp_stc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/net/gro.h"

void __kabi_wrap_qca_cld3_wcn7750_c5_dp_get_tx_resource(struct wlan_dp_link * __kf_p0, struct qdf_mac_addr * __kf_p1) {
    (dp_get_tx_resource)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c5_dp_is_low_tput_gro_enable(struct wlan_dp_psoc_context * __kf_p0) {
    return (dp_is_low_tput_gro_enable)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c5_dp_rx_enqueue_pkt(ol_txrx_soc_handle __kf_p0, qdf_nbuf_t __kf_p1) {
    return (dp_rx_enqueue_pkt)(__kf_p0, __kf_p1);
}

qdf_napi_struct * __kabi_wrap_qca_cld3_wcn7750_c5_dp_rx_get_napi_context(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1) {
    return (dp_rx_get_napi_context)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_dp_rx_pkt_da_check(struct wlan_dp_intf * __kf_p0, qdf_nbuf_t __kf_p1) {
    (dp_rx_pkt_da_check)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qca_cld3_wcn7750_c5_preempt_count(void) {
    return (preempt_count)();
}

bool __kabi_wrap_qca_cld3_wcn7750_c5_qdf_in_atomic(void) {
    return (qdf_in_atomic)();
}

void __kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_cb_update_vdev_id(struct sk_buff * __kf_p0, uint8_t __kf_p1) {
    (qdf_nbuf_cb_update_vdev_id)(__kf_p0, __kf_p1);
}

uint16_t __kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_data_get_tcp_dst_port(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_data_get_tcp_dst_port)(__kf_p0);
}

uint16_t __kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_data_get_tcp_src_port(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_data_get_tcp_src_port)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_data_is_arp_req(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_data_is_arp_req)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_data_is_arp_rsp(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_data_is_arp_rsp)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_data_is_dns_query(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_data_is_dns_query)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_data_is_dns_response(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_data_is_dns_response)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_data_is_icmpv4_req(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_data_is_icmpv4_req)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_data_is_icmpv4_rsp(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_data_is_icmpv4_rsp)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_data_is_ipv4_mcast_pkt(uint8_t * __kf_p0) {
    return (qdf_nbuf_data_is_ipv4_mcast_pkt)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_data_is_ipv6_mcast_pkt(uint8_t * __kf_p0) {
    return (qdf_nbuf_data_is_ipv6_mcast_pkt)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_data_is_tcp_ack(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_data_is_tcp_ack)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_data_is_tcp_syn(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_data_is_tcp_syn)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_data_is_tcp_syn_ack(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_data_is_tcp_syn_ack)(__kf_p0);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_get_arp_src_ip(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_get_arp_src_ip)(__kf_p0);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_get_arp_tgt_ip(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_get_arp_tgt_ip)(__kf_p0);
}

uint8_t * __kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_get_dns_domain_name(qdf_nbuf_t __kf_p0, uint32_t __kf_p1) {
    return (qdf_nbuf_get_dns_domain_name)(__kf_p0, __kf_p1);
}

enum qdf_proto_subtype __kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_get_eapol_subtype(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_get_eapol_subtype)(__kf_p0);
}

enum qdf_proto_subtype __kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_get_icmp_subtype(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_get_icmp_subtype)(__kf_p0);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_get_icmpv4_src_ip(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_get_icmpv4_src_ip)(__kf_p0);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_get_icmpv4_tgt_ip(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_get_icmpv4_tgt_ip)(__kf_p0);
}

enum qdf_proto_subtype __kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_get_icmpv6_subtype(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_get_icmpv6_subtype)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_ipa_owned_get(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_ipa_owned_get)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_is_arp_local(qdf_nbuf_t __kf_p0, uint8_t * __kf_p1) {
    return (qdf_nbuf_is_arp_local)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_is_ipv4_fragment(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_is_ipv4_fragment)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_is_ipv4_pkt(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_is_ipv4_pkt)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_is_ipv4_tcp_pkt(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_is_ipv4_tcp_pkt)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_is_ipv4_udp_pkt(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_is_ipv4_udp_pkt)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_is_mcast_replay(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_is_mcast_replay)(__kf_p0);
}

int32_t __kabi_wrap_qca_cld3_wcn7750_c5_qdf_str_ncmp(const char * __kf_p0, const char * __kf_p1, qdf_size_t __kf_p2) {
    return (qdf_str_ncmp)(__kf_p0, __kf_p1, __kf_p2);
}

qdf_time_t __kabi_wrap_qca_cld3_wcn7750_c5_qdf_system_msecs_to_ticks(uint32_t __kf_p0) {
    return (qdf_system_msecs_to_ticks)(__kf_p0);
}

qdf_time_t __kabi_wrap_qca_cld3_wcn7750_c5_qdf_system_ticks(void) {
    return (qdf_system_ticks)();
}

void __kabi_wrap_qca_cld3_wcn7750_c5_skb_reset_mac_header(struct sk_buff * __kf_p0) {
    (skb_reset_mac_header)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c5_wlan_dp_stc_check_n_track_rx_flow_features(struct wlan_dp_psoc_context * __kf_p0, qdf_nbuf_t __kf_p1) {
    return (wlan_dp_stc_check_n_track_rx_flow_features)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_wlan_dp_stc_mark_ping_ts(struct wlan_dp_psoc_context * __kf_p0, uint16_t __kf_p1) {
    (wlan_dp_stc_mark_ping_ts)(__kf_p0, __kf_p1);
}

/* TU wlan_dp_txrx | 42 static-inline wrappers | 0 asm helpers | tracepoints=false */
