/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c5::wlan_dp_bus_bandwidth */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/dp/core/src/wlan_dp_bus_bandwidth.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/dp/core/inc/wlan_dp_main.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/src/wlan_objmgr_psoc_obj_i.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/ipa/dispatcher/inc/wlan_ipa_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/mlme/core/inc/wlan_mlme_vdev_mgr_interface.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/connection_mgr/dispatcher/inc/wlan_cm_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_net_stats.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/dp/core/inc/wlan_dp_periodic_sta_stats.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/mlme/dispatcher/inc/wlan_mlme_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/dp/core/inc/wlan_dp_txrx.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/inc/cdp_txrx_host_stats.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/umac/mlme/connection_mgr/dispatcher/inc/wlan_cm_roam_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/dp/core/inc/wlan_dp_haps.h"

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c5_cdp_display_stats(ol_txrx_soc_handle __kf_p0, uint16_t __kf_p1, enum qdf_stats_verbosity_level __kf_p2) {
    return (cdp_display_stats)(__kf_p0, __kf_p1, __kf_p2);
}

bool __kabi_wrap_qca_cld3_wcn7750_c5_cdp_display_txrx_hw_info(ol_txrx_soc_handle __kf_p0) {
    return (cdp_display_txrx_hw_info)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c5_cdp_get_bus_lvl_high(ol_txrx_soc_handle __kf_p0) {
    return (cdp_get_bus_lvl_high)(__kf_p0);
}

A_STATUS __kabi_wrap_qca_cld3_wcn7750_c5_cdp_get_intra_bss_fwd_pkts_count(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, uint64_t * __kf_p2, uint64_t * __kf_p3) {
    return (cdp_get_intra_bss_fwd_pkts_count)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

int __kabi_wrap_qca_cld3_wcn7750_c5_cdp_get_num_rx_contexts(ol_txrx_soc_handle __kf_p0) {
    return (cdp_get_num_rx_contexts)(__kf_p0);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c5_cdp_get_tx_rings_grp_bitmap(ol_txrx_soc_handle __kf_p0) {
    return (cdp_get_tx_rings_grp_bitmap)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_cdp_pdev_reset_bundle_require_flag(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1) {
    (cdp_pdev_reset_bundle_require_flag)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_cdp_pdev_reset_driver_del_ack(void * __kf_p0, uint8_t __kf_p1) {
    (cdp_pdev_reset_driver_del_ack)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_cdp_set_bus_vote_lvl_high(ol_txrx_soc_handle __kf_p0, bool __kf_p1) {
    (cdp_set_bus_vote_lvl_high)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_cdp_set_rtpm_tput_policy_requirement(ol_txrx_soc_handle __kf_p0, bool __kf_p1) {
    (cdp_set_rtpm_tput_policy_requirement)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c5_cds_is_driver_in_bad_state(void) {
    return (cds_is_driver_in_bad_state)();
}

bool __kabi_wrap_qca_cld3_wcn7750_c5_cds_is_load_or_unload_in_progress(void) {
    return (cds_is_load_or_unload_in_progress)();
}

bool __kabi_wrap_qca_cld3_wcn7750_c5_cds_is_packet_log_enabled(void) {
    return (cds_is_packet_log_enabled)();
}

void __kabi_wrap_qca_cld3_wcn7750_c5_cds_sched_handle_rx_thread_affinity_req(bool __kf_p0) {
    (cds_sched_handle_rx_thread_affinity_req)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c5_cds_sched_handle_throughput_req(bool __kf_p0) {
    return (cds_sched_handle_throughput_req)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_dp_periodic_sta_stats_display(struct wlan_dp_psoc_context * __kf_p0) {
    (dp_periodic_sta_stats_display)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c5_dp_rx_gro_flush_ind(ol_txrx_soc_handle __kf_p0, int __kf_p1, enum dp_rx_gro_flush_code __kf_p2) {
    return (dp_rx_gro_flush_ind)(__kf_p0, __kf_p1, __kf_p2);
}

unsigned long __kabi_wrap_qca_cld3_wcn7750_c5_find_next_bit(const unsigned long * __kf_p0, unsigned long __kf_p1, unsigned long __kf_p2) {
    return (find_next_bit)(__kf_p0, __kf_p1, __kf_p2);
}

uint16_t __kabi_wrap_qca_cld3_wcn7750_c5_hif_get_perf_cluster_bitmap(void) {
    return (hif_get_perf_cluster_bitmap)();
}

void __kabi_wrap_qca_cld3_wcn7750_c5_pld_get_cpumask_for_wlan_tx_comp_interrupts(struct device * __kf_p0, unsigned int * __kf_p1) {
    (pld_get_cpumask_for_wlan_tx_comp_interrupts)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qca_cld3_wcn7750_c5_qdf_atomic_test_and_clear_bit(int __kf_p0, volatile unsigned long * __kf_p1) {
    return (qdf_atomic_test_and_clear_bit)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qca_cld3_wcn7750_c5_qdf_atomic_test_and_set_bit(int __kf_p0, volatile unsigned long * __kf_p1) {
    return (qdf_atomic_test_and_set_bit)(__kf_p0, __kf_p1);
}

uint64_t __kabi_wrap_qca_cld3_wcn7750_c5_qdf_do_div(uint64_t __kf_p0, uint32_t __kf_p1) {
    return (qdf_do_div)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_qdf_dp_trace_apply_tput_policy(bool __kf_p0) {
    (qdf_dp_trace_apply_tput_policy)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_qdf_dp_trace_dump_stats(void) {
    (qdf_dp_trace_dump_stats)();
}

uint64_t __kabi_wrap_qca_cld3_wcn7750_c5_qdf_log_timestamp_to_usecs(uint64_t __kf_p0) {
    return (qdf_log_timestamp_to_usecs)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_qdf_net_stats_add_tx_pkts(qdf_net_dev_stats * __kf_p0, uint32_t __kf_p1) {
    (qdf_net_stats_add_tx_pkts)(__kf_p0, __kf_p1);
}

unsigned long __kabi_wrap_qca_cld3_wcn7750_c5_qdf_net_stats_get_rx_pkts(qdf_net_dev_stats * __kf_p0) {
    return (qdf_net_stats_get_rx_pkts)(__kf_p0);
}

unsigned long __kabi_wrap_qca_cld3_wcn7750_c5_qdf_net_stats_get_tx_bytes(qdf_net_dev_stats * __kf_p0) {
    return (qdf_net_stats_get_tx_bytes)(__kf_p0);
}

unsigned long __kabi_wrap_qca_cld3_wcn7750_c5_qdf_net_stats_get_tx_pkts(qdf_net_dev_stats * __kf_p0) {
    return (qdf_net_stats_get_tx_pkts)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c5_qdf_topology_physical_package_id(unsigned int __kf_p0) {
    return (qdf_topology_physical_package_id)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c5_ucfg_ipa_is_fw_wdi_activated(struct wlan_objmgr_psoc * __kf_p0) {
    return (ucfg_ipa_is_fw_wdi_activated)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c5_ucfg_ipa_set_perf_level(struct wlan_objmgr_pdev * __kf_p0, uint64_t __kf_p1, uint64_t __kf_p2) {
    return (ucfg_ipa_set_perf_level)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_ucfg_ipa_uc_stat_query(struct wlan_objmgr_pdev * __kf_p0, uint32_t * __kf_p1, uint32_t * __kf_p2) {
    (ucfg_ipa_uc_stat_query)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_ucfg_ipa_uc_stat_request(struct wlan_objmgr_pdev * __kf_p0, uint8_t __kf_p1) {
    (ucfg_ipa_uc_stat_request)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_ucfg_ipa_update_tx_stats(struct wlan_objmgr_pdev * __kf_p0, uint64_t __kf_p1, uint64_t __kf_p2) {
    (ucfg_ipa_update_tx_stats)(__kf_p0, __kf_p1, __kf_p2);
}

struct wlan_objmgr_peer * __kabi_wrap_qca_cld3_wcn7750_c5_wlan_vdev_get_bsspeer(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_get_bsspeer)(__kf_p0);
}

/* TU wlan_dp_bus_bandwidth | 37 static-inline wrappers | 0 asm helpers | tracepoints=false */
