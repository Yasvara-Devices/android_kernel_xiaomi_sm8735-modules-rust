/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c6::wma_features */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/cds/inc/cds_ieee80211_common.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/wma/inc/wma.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/mac/src/sys/common/inc/wlan_qct_sys.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/inc/cdp_txrx_tx_delay.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/inc/cdp_txrx_peer_ops.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/mac/src/pe/lim/lim_session_utils.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/cfg/inc/cfg_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/utils/fwlog/dbglog_host.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/bmi/inc/ol_fw.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/wma/inc/wma_internal.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/wma/src/wma_nan_datapath.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/pmo/dispatcher/inc/wlan_pmo_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/scan/inc/target_if_scan.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/utils/logging/inc/wlan_roam_debug.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/cp_stats/dispatcher/inc/wlan_cp_stats_mc_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/target_if/nan/inc/target_if_nan.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/connection_mgr/dispatcher/inc/wlan_cm_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/inc/cdp_txrx_host_stats.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/target_if/connection_mgr/inc/target_if_cm_roam_event.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlo_mgr/inc/wlan_mlo_mgr_peer.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlo_mgr/inc/wlan_mlo_mgr_sta.h"

__u16 __kabi_wrap_qca_cld3_wcn7750_c6___fswab16(__u16 __kf_p0) {
    return (__fswab16)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c6_cdp_peer_is_vdev_restore_last_peer(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, uint8_t * __kf_p2) {
    return (cdp_peer_is_vdev_restore_last_peer)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_cdp_peer_set_tdls_offchan_enabled(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, uint8_t * __kf_p2, bool __kf_p3) {
    (cdp_peer_set_tdls_offchan_enabled)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_cdp_peer_update_last_real_peer(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, uint8_t __kf_p2, bool __kf_p3) {
    (cdp_peer_update_last_real_peer)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_cdp_tx_delay(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, uint32_t * __kf_p2, uint32_t * __kf_p3, int __kf_p4) {
    (cdp_tx_delay)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_cdp_tx_delay_hist(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, uint16_t * __kf_p2, int __kf_p3) {
    (cdp_tx_delay_hist)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_cdp_tx_packet_count(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, uint16_t * __kf_p2, uint16_t * __kf_p3, int __kf_p4) {
    (cdp_tx_packet_count)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_cdp_tx_set_compute_interval(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, uint32_t __kf_p2) {
    (cdp_tx_set_compute_interval)(__kf_p0, __kf_p1, __kf_p2);
}

uint64_t __kabi_wrap_qca_cld3_wcn7750_c6_qdf_get_monotonic_boottime(void) {
    return (qdf_get_monotonic_boottime)();
}

qdf_time_t __kabi_wrap_qca_cld3_wcn7750_c6_qdf_get_system_uptime(void) {
    return (qdf_get_system_uptime)();
}

enum qdf_proto_subtype __kabi_wrap_qca_cld3_wcn7750_c6_qdf_nbuf_data_get_arp_subtype(uint8_t * __kf_p0) {
    return (qdf_nbuf_data_get_arp_subtype)(__kf_p0);
}

enum qdf_proto_subtype __kabi_wrap_qca_cld3_wcn7750_c6_qdf_nbuf_data_get_dhcp_subtype(uint8_t * __kf_p0) {
    return (qdf_nbuf_data_get_dhcp_subtype)(__kf_p0);
}

enum qdf_proto_subtype __kabi_wrap_qca_cld3_wcn7750_c6_qdf_nbuf_data_get_eapol_subtype(uint8_t * __kf_p0) {
    return (qdf_nbuf_data_get_eapol_subtype)(__kf_p0);
}

enum qdf_proto_subtype __kabi_wrap_qca_cld3_wcn7750_c6_qdf_nbuf_data_get_icmp_subtype(uint8_t * __kf_p0) {
    return (qdf_nbuf_data_get_icmp_subtype)(__kf_p0);
}

enum qdf_proto_subtype __kabi_wrap_qca_cld3_wcn7750_c6_qdf_nbuf_data_get_icmpv6_subtype(uint8_t * __kf_p0) {
    return (qdf_nbuf_data_get_icmpv6_subtype)(__kf_p0);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c6_qdf_nbuf_data_get_ipv4_proto(uint8_t * __kf_p0) {
    return (qdf_nbuf_data_get_ipv4_proto)(__kf_p0);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c6_qdf_nbuf_data_get_ipv6_proto(uint8_t * __kf_p0) {
    return (qdf_nbuf_data_get_ipv6_proto)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c6_qdf_nbuf_data_is_ipv4_dhcp_pkt(uint8_t * __kf_p0) {
    return (qdf_nbuf_data_is_ipv4_dhcp_pkt)(__kf_p0);
}

qdf_time_t __kabi_wrap_qca_cld3_wcn7750_c6_qdf_system_msecs_to_ticks(uint32_t __kf_p0) {
    return (qdf_system_msecs_to_ticks)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c6_qdf_system_time_after_eq(qdf_time_t __kf_p0, qdf_time_t __kf_p1) {
    return (qdf_system_time_after_eq)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c6_qdf_system_time_before(qdf_time_t __kf_p0, qdf_time_t __kf_p1) {
    return (qdf_system_time_before)(__kf_p0, __kf_p1);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c6_wma_ndp_get_eventid_from_tlvtag(uint32_t __kf_p0) {
    return (wma_ndp_get_eventid_from_tlvtag)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c6_wma_ndp_wow_event_callback(void * __kf_p0, void * __kf_p1, uint32_t __kf_p2, uint32_t __kf_p3) {
    return (wma_ndp_wow_event_callback)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

/* TU wma_features | 23 static-inline wrappers | 0 asm helpers | tracepoints=false */
