/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c5::wlan_dp_softap_txrx */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/dp/core/inc/wlan_dp_priv.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/dp/core/inc/wlan_dp_main.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/dp/core/inc/wlan_dp_txrx.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/inc/cdp_txrx_peer_ops.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/inc/cdp_txrx_flow_ctrl_v2.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/nan/dispatcher/inc/nan_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/connection_mgr/dispatcher/inc/wlan_cm_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/cds/inc/cds_utils.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/dp/core/src/wlan_dp_bus_bandwidth.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/tdls/dispatcher/inc/wlan_tdls_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_net_stats.h"

__u16 __kabi_wrap_qca_cld3_wcn7750_c5___fswab16(__u16 __kf_p0) {
    return (__fswab16)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_cdp_dump_flow_pool_info(struct cdp_soc_t * __kf_p0) {
    (cdp_dump_flow_pool_info)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_cdp_peer_get_info_by_peer_addr(ol_txrx_soc_handle __kf_p0, uint8_t * __kf_p1, uint8_t __kf_p2, struct cdp_peer_output_param * __kf_p3) {
    (cdp_peer_get_info_by_peer_addr)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_cds_host_diag_log_work(qdf_wake_lock_t * __kf_p0, uint32_t __kf_p1, uint32_t __kf_p2) {
    (cds_host_diag_log_work)(__kf_p0, __kf_p1, __kf_p2);
}

bool __kabi_wrap_qca_cld3_wcn7750_c5_cds_is_driver_transitioning(void) {
    return (cds_is_driver_transitioning)();
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c5_dp_get_hlp_peer_state(struct wlan_dp_intf * __kf_p0, struct qdf_mac_addr * __kf_p1) {
    return (dp_get_hlp_peer_state)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c5_dp_nbuf_nontso_linearize(qdf_nbuf_t __kf_p0) {
    return (dp_nbuf_nontso_linearize)(__kf_p0);
}

qdf_nbuf_t __kabi_wrap_qca_cld3_wcn7750_c5_dp_nbuf_orphan(struct wlan_dp_intf * __kf_p0, qdf_nbuf_t __kf_p1) {
    return (dp_nbuf_orphan)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c5_dp_rx_pkt_tracepoints_enabled(void) {
    return (dp_rx_pkt_tracepoints_enabled)();
}

void __kabi_wrap_qca_cld3_wcn7750_c5_dp_set_peer_search_idx(qdf_nbuf_t __kf_p0, struct cdp_peer_output_param * __kf_p1) {
    (dp_set_peer_search_idx)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c5_dp_softap_handle_hlp(struct wlan_dp_intf * __kf_p0, struct qdf_mac_addr * __kf_p1) {
    return (dp_softap_handle_hlp)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_qdf_atomic_clear_bit(int __kf_p0, volatile unsigned long * __kf_p1) {
    (qdf_atomic_clear_bit)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_qdf_atomic_set_bit(int __kf_p0, volatile unsigned long * __kf_p1) {
    (qdf_atomic_set_bit)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qca_cld3_wcn7750_c5_qdf_atomic_test_bit(int __kf_p0, volatile unsigned long * __kf_p1) {
    return (qdf_atomic_test_bit)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_qdf_dp_trace_data_pkt(qdf_nbuf_t __kf_p0, uint8_t __kf_p1, enum QDF_DP_TRACE_ID __kf_p2, uint16_t __kf_p3, enum qdf_proto_dir __kf_p4) {
    (qdf_dp_trace_data_pkt)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

bool __kabi_wrap_qca_cld3_wcn7750_c5_qdf_dp_trace_log_pkt(uint8_t __kf_p0, struct sk_buff * __kf_p1, enum qdf_proto_dir __kf_p2, uint8_t __kf_p3, enum QDF_OPMODE __kf_p4) {
    return (qdf_dp_trace_log_pkt)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_qdf_dp_trace_set_track(qdf_nbuf_t __kf_p0, enum qdf_proto_dir __kf_p1) {
    (qdf_dp_trace_set_track)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qca_cld3_wcn7750_c5_qdf_get_smp_processor_id(void) {
    return (qdf_get_smp_processor_id)();
}

uint8_t * __kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_data(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_data)(__kf_p0);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_data_get_ipv4_tos(uint8_t * __kf_p0) {
    return (qdf_nbuf_data_get_ipv4_tos)(__kf_p0);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_data_get_ipv6_tc(uint8_t * __kf_p0) {
    return (qdf_nbuf_data_get_ipv6_tc)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_data_is_ipv4_pkt(uint8_t * __kf_p0) {
    return (qdf_nbuf_data_is_ipv4_pkt)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_data_set_ipv4_tos(uint8_t * __kf_p0, uint8_t __kf_p1) {
    (qdf_nbuf_data_set_ipv4_tos)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_data_set_ipv6_tc(uint8_t * __kf_p0, uint8_t __kf_p1) {
    (qdf_nbuf_data_set_ipv6_tc)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_dev_kfree(qdf_nbuf_t __kf_p0) {
    (qdf_nbuf_dev_kfree)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_free(qdf_nbuf_t __kf_p0) {
    (qdf_nbuf_free)(__kf_p0);
}

enum qdf_proto_subtype __kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_get_dhcp_subtype(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_get_dhcp_subtype)(__kf_p0);
}

uint16_t __kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_get_gso_segs(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_get_gso_segs)(__kf_p0);
}

uint16_t __kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_get_protocol(struct sk_buff * __kf_p0) {
    return (qdf_nbuf_get_protocol)(__kf_p0);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_get_tso_num_seg(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_get_tso_num_seg)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_is_ipv4_last_fragment(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_is_ipv4_last_fragment)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_is_ipv6_pkt(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_is_ipv6_pkt)(__kf_p0);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_is_tso(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_is_tso)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_kfree(qdf_nbuf_t __kf_p0) {
    (qdf_nbuf_kfree)(__kf_p0);
}

qdf_size_t __kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_len(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_len)(__kf_p0);
}

qdf_nbuf_t __kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_next(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_next)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_pkt_type_is_bcast(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_pkt_type_is_bcast)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_pkt_type_is_mcast(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_pkt_type_is_mcast)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_set_dev(qdf_nbuf_t __kf_p0, qdf_netdev_t __kf_p1) {
    (qdf_nbuf_set_dev)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_set_next(qdf_nbuf_t __kf_p0, qdf_nbuf_t __kf_p1) {
    (qdf_nbuf_set_next)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_qdf_nbuf_set_protocol_eth_tye_trans(qdf_nbuf_t __kf_p0) {
    (qdf_nbuf_set_protocol_eth_tye_trans)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_qdf_net_buf_debug_acquire_skb(qdf_nbuf_t __kf_p0, const char * __kf_p1, uint32_t __kf_p2) {
    (qdf_net_buf_debug_acquire_skb)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_qdf_net_buf_debug_release_skb(qdf_nbuf_t __kf_p0) {
    (qdf_net_buf_debug_release_skb)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_qdf_net_stats_add_tx_bytes(qdf_net_dev_stats * __kf_p0, uint32_t __kf_p1) {
    (qdf_net_stats_add_tx_bytes)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_qdf_net_stats_inc_tx_dropped(qdf_net_dev_stats * __kf_p0) {
    (qdf_net_stats_inc_tx_dropped)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_wlan_dp_pkt_add_timestamp(struct wlan_dp_intf * __kf_p0, enum qdf_pkt_timestamp_index __kf_p1, qdf_nbuf_t __kf_p2) {
    (wlan_dp_pkt_add_timestamp)(__kf_p0, __kf_p1, __kf_p2);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c5_wlan_vdev_mlme_feat_ext2_cap_get(struct wlan_objmgr_vdev * __kf_p0, uint32_t __kf_p1) {
    return (wlan_vdev_mlme_feat_ext2_cap_get)(__kf_p0, __kf_p1);
}

/* TU wlan_dp_softap_txrx | 47 static-inline wrappers | 0 asm helpers | tracepoints=false */
