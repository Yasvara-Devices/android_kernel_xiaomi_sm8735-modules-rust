/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c4::dp_main */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/ipa/dispatcher/inc/wlan_ipa_obj_mgmt_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_lro.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hal/wifi3.0/hal_hw_headers.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hal/wifi3.0/hal_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_types.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_rings.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_tx.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_tx_desc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_rx.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/cmn_dp_api/dp_ratetable.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/inc/cdp_txrx_cmn_reg.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/dp/core/src/wlan_dp_fisa_rx.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/fw-api/fw/htt_ppdu_stats.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/fw-api/fw/wlan_module_ids.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/fw-api/fw/enet.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/inc/cdp_txrx_flow_ctrl_v2.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/dp/core/inc/wlan_dp_swlm.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/dp/inc/target_if_dp.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_ssr_driver_dump.h"

struct dp_peer * __kabi_wrap_qca_cld3_wcn7750_c4___dp_peer_get_ref_by_id(struct dp_soc * __kf_p0, uint16_t __kf_p1, enum dp_mod_id __kf_p2) {
    return (__dp_peer_get_ref_by_id)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_cdp_dump_flow_pool_info(struct cdp_soc_t * __kf_p0) {
    (cdp_dump_flow_pool_info)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c4_cdp_get_arch_type_from_devid(uint16_t __kf_p0) {
    return (cdp_get_arch_type_from_devid)(__kf_p0);
}

struct dp_soc * __kabi_wrap_qca_cld3_wcn7750_c4_cdp_soc_t_to_dp_soc(struct cdp_soc_t * __kf_p0) {
    return (cdp_soc_t_to_dp_soc)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c4_dp_calculate_target_pdev_id_from_host_pdev_id(struct dp_soc * __kf_p0, uint32_t __kf_p1) {
    return (dp_calculate_target_pdev_id_from_host_pdev_id)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_cfg_event_record_mlo_setup_vdev_update_evt(struct dp_soc * __kf_p0, struct dp_peer * __kf_p1, struct dp_vdev * __kf_p2, struct dp_vdev * __kf_p3) {
    (dp_cfg_event_record_mlo_setup_vdev_update_evt)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_cfg_event_record_peer_evt(struct dp_soc * __kf_p0, enum dp_cfg_event_type __kf_p1, struct dp_peer * __kf_p2, struct dp_vdev * __kf_p3, uint8_t __kf_p4) {
    (dp_cfg_event_record_peer_evt)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_cfg_event_record_peer_setup_evt(struct dp_soc * __kf_p0, enum dp_cfg_event_type __kf_p1, struct dp_peer * __kf_p2, struct dp_vdev * __kf_p3, uint8_t __kf_p4, struct cdp_peer_setup_info * __kf_p5) {
    (dp_cfg_event_record_peer_setup_evt)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_cfg_event_record_vdev_evt(struct dp_soc * __kf_p0, enum dp_cfg_event_type __kf_p1, struct dp_vdev * __kf_p2) {
    (dp_cfg_event_record_vdev_evt)(__kf_p0, __kf_p1, __kf_p2);
}

bool __kabi_wrap_qca_cld3_wcn7750_c4_dp_check_umac_reset_in_progress(struct dp_soc * __kf_p0) {
    return (dp_check_umac_reset_in_progress)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_clear_peer_internal(struct dp_soc * __kf_p0, struct dp_peer * __kf_p1) {
    (dp_clear_peer_internal)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_dump_srng_high_wm_stats(struct dp_soc * __kf_p0, uint64_t __kf_p1) {
    (dp_dump_srng_high_wm_stats)(__kf_p0, __kf_p1);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c4_dp_get_chip_id(struct dp_soc * __kf_p0) {
    return (dp_get_chip_id)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_get_link_peers_ref_from_mld_peer(struct dp_soc * __kf_p0, struct dp_peer * __kf_p1, struct dp_mld_link_peers * __kf_p2, enum dp_mod_id __kf_p3) {
    (dp_get_link_peers_ref_from_mld_peer)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

int __kabi_wrap_qca_cld3_wcn7750_c4_dp_get_lmac_id_for_pdev_id(struct dp_soc * __kf_p0, uint32_t __kf_p1, uint32_t __kf_p2) {
    return (dp_get_lmac_id_for_pdev_id)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_qca_cld3_wcn7750_c4_dp_get_mac_id_for_pdev(uint32_t __kf_p0, uint32_t __kf_p1) {
    return (dp_get_mac_id_for_pdev)(__kf_p0, __kf_p1);
}

struct dp_pdev * __kabi_wrap_qca_cld3_wcn7750_c4_dp_get_pdev_for_lmac_id(struct dp_soc * __kf_p0, uint32_t __kf_p1) {
    return (dp_get_pdev_for_lmac_id)(__kf_p0, __kf_p1);
}

struct dp_pdev * __kabi_wrap_qca_cld3_wcn7750_c4_dp_get_pdev_from_soc_pdev_id_wifi3(struct dp_soc * __kf_p0, uint8_t __kf_p1) {
    return (dp_get_pdev_from_soc_pdev_id_wifi3)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_get_rx_reo_queue_info(struct cdp_soc_t * __kf_p0, uint8_t __kf_p1) {
    (dp_get_rx_reo_queue_info)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qca_cld3_wcn7750_c4_dp_get_target_pdev_id_for_host_pdev_id(struct dp_soc * __kf_p0, uint32_t __kf_p1) {
    return (dp_get_target_pdev_id_for_host_pdev_id)(__kf_p0, __kf_p1);
}

struct dp_peer * __kabi_wrap_qca_cld3_wcn7750_c4_dp_get_tgt_peer_from_peer(struct dp_peer * __kf_p0) {
    return (dp_get_tgt_peer_from_peer)(__kf_p0);
}

struct dp_txrx_peer * __kabi_wrap_qca_cld3_wcn7750_c4_dp_get_txrx_peer(struct dp_peer * __kf_p0) {
    return (dp_get_txrx_peer)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_hmwds_ast_add_notify(struct dp_peer * __kf_p0, uint8_t * __kf_p1, enum cdp_txrx_ast_entry_type __kf_p2, QDF_STATUS __kf_p3, bool __kf_p4) {
    (dp_hmwds_ast_add_notify)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_init_tso_stats(struct dp_pdev * __kf_p0) {
    (dp_init_tso_stats)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c4_dp_is_monitor_mode_using_poll(struct dp_soc * __kf_p0) {
    return (dp_is_monitor_mode_using_poll)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c4_dp_is_msi_group_number_invalid(struct dp_soc * __kf_p0, int __kf_p1, int __kf_p2) {
    return (dp_is_msi_group_number_invalid)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_link_peer_add_mld_peer(struct dp_peer * __kf_p0, struct dp_peer * __kf_p1) {
    (dp_link_peer_add_mld_peer)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c4_dp_local_pkt_capture_tx_config(struct dp_pdev * __kf_p0) {
    return (dp_local_pkt_capture_tx_config)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_mld_peer_add_link_peer(struct dp_peer * __kf_p0, struct dp_peer * __kf_p1, uint8_t __kf_p2) {
    (dp_mld_peer_add_link_peer)(__kf_p0, __kf_p1, __kf_p2);
}

struct dp_peer * __kabi_wrap_qca_cld3_wcn7750_c4_dp_mld_peer_find_hash_find(struct dp_soc * __kf_p0, uint8_t * __kf_p1, int __kf_p2, uint8_t __kf_p3, enum dp_mod_id __kf_p4) {
    return (dp_mld_peer_find_hash_find)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_mld_peer_init_link_peers_info(struct dp_peer * __kf_p0) {
    (dp_mld_peer_init_link_peers_info)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c4_dp_mon_config_mon_fcs_cap(struct dp_soc * __kf_p0, struct dp_pdev * __kf_p1, uint8_t __kf_p2) {
    return (dp_mon_config_mon_fcs_cap)(__kf_p0, __kf_p1, __kf_p2);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c4_dp_mon_enh_tx_capt_wrapper(struct dp_pdev * __kf_p0, cdp_config_param_type __kf_p1) {
    return (dp_mon_enh_tx_capt_wrapper)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c4_dp_mon_mode_local_pkt_capture(struct dp_soc * __kf_p0) {
    return (dp_mon_mode_local_pkt_capture)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c4_dp_mon_soc_attach_wrapper(struct dp_soc * __kf_p0) {
    return (dp_mon_soc_attach_wrapper)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c4_dp_mon_soc_detach_wrapper(struct dp_soc * __kf_p0) {
    return (dp_mon_soc_detach_wrapper)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_config_debug_sniffer(struct dp_pdev * __kf_p0, int __kf_p1) {
    return (dp_monitor_config_debug_sniffer)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_config_enh_rx_capture(struct dp_pdev * __kf_p0, uint32_t __kf_p1) {
    return (dp_monitor_config_enh_rx_capture)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_config_undecoded_metadata_capture(struct dp_pdev * __kf_p0, int __kf_p1) {
    return (dp_monitor_config_undecoded_metadata_capture)(__kf_p0, __kf_p1);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_drop_packets_for_mac(struct dp_pdev * __kf_p0, uint32_t __kf_p1, uint32_t __kf_p2) {
    return (dp_monitor_drop_packets_for_mac)(__kf_p0, __kf_p1, __kf_p2);
}

enum reg_wifi_band __kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_get_chan_band(struct dp_pdev * __kf_p0, uint8_t __kf_p1) {
    return (dp_monitor_get_chan_band)(__kf_p0, __kf_p1);
}

qdf_freq_t __kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_get_chan_freq(struct dp_vdev * __kf_p0) {
    return (dp_monitor_get_chan_freq)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_get_chan_num(struct dp_vdev * __kf_p0) {
    return (dp_monitor_get_chan_num)(__kf_p0);
}

struct qdf_mem_multi_page_t * __kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_get_link_desc_pages(struct dp_soc * __kf_p0, uint32_t __kf_p1) {
    return (dp_monitor_get_link_desc_pages)(__kf_p0, __kf_p1);
}

hal_ring_handle_t __kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_get_link_desc_ring(struct dp_soc * __kf_p0, uint32_t __kf_p1) {
    return (dp_monitor_get_link_desc_ring)(__kf_p0, __kf_p1);
}

uint32_t * __kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_get_total_link_descs(struct dp_soc * __kf_p0, uint32_t __kf_p1) {
    return (dp_monitor_get_total_link_descs)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_htt_srng_setup(struct dp_soc * __kf_p0, struct dp_pdev * __kf_p1, int __kf_p2, int __kf_p3) {
    return (dp_monitor_htt_srng_setup)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_invalid_peer_update_pdev_stats(struct dp_soc * __kf_p0, struct dp_pdev * __kf_p1) {
    (dp_monitor_invalid_peer_update_pdev_stats)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_is_chan_band_known(struct dp_pdev * __kf_p0, uint8_t __kf_p1) {
    return (dp_monitor_is_chan_band_known)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_is_enable_mcopy_mode(struct dp_pdev * __kf_p0) {
    return (dp_monitor_is_enable_mcopy_mode)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_is_rx_cap_enabled(struct dp_peer * __kf_p0) {
    return (dp_monitor_is_rx_cap_enabled)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_is_tx_cap_enabled(struct dp_peer * __kf_p0) {
    return (dp_monitor_is_tx_cap_enabled)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_modularized_enable(void) {
    return (dp_monitor_modularized_enable)();
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_neighbour_peer_list_remove(struct dp_pdev * __kf_p0, struct dp_vdev * __kf_p1, struct dp_neighbour_peer * __kf_p2) {
    (dp_monitor_neighbour_peer_list_remove)(__kf_p0, __kf_p1, __kf_p2);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_pdev_attach(struct dp_pdev * __kf_p0) {
    return (dp_monitor_pdev_attach)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_pdev_config_scan_spcl_vap(struct dp_pdev * __kf_p0, bool __kf_p1) {
    (dp_monitor_pdev_config_scan_spcl_vap)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_pdev_deinit(struct dp_pdev * __kf_p0) {
    return (dp_monitor_pdev_deinit)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_pdev_detach(struct dp_pdev * __kf_p0) {
    return (dp_monitor_pdev_detach)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_pdev_get_filter_mcast_data(struct cdp_pdev * __kf_p0) {
    return (dp_monitor_pdev_get_filter_mcast_data)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_pdev_get_filter_non_data(struct cdp_pdev * __kf_p0) {
    return (dp_monitor_pdev_get_filter_non_data)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_pdev_get_filter_ucast_data(struct cdp_pdev * __kf_p0) {
    return (dp_monitor_pdev_get_filter_ucast_data)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_pdev_init(struct dp_pdev * __kf_p0) {
    return (dp_monitor_pdev_init)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_pdev_reset_scan_spcl_vap_stats_enable(struct dp_pdev * __kf_p0, bool __kf_p1) {
    (dp_monitor_pdev_reset_scan_spcl_vap_stats_enable)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_pdev_set_mon_vdev(struct dp_vdev * __kf_p0) {
    (dp_monitor_pdev_set_mon_vdev)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_peer_attach(struct dp_soc * __kf_p0, struct dp_peer * __kf_p1) {
    return (dp_monitor_peer_attach)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_peer_detach(struct dp_soc * __kf_p0, struct dp_peer * __kf_p1) {
    return (dp_monitor_peer_detach)(__kf_p0, __kf_p1);
}

struct cdp_peer_rate_stats_ctx * __kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_peer_get_peerstats_ctx(struct dp_soc * __kf_p0, struct dp_peer * __kf_p1) {
    return (dp_monitor_peer_get_peerstats_ctx)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_peer_reset_stats(struct dp_soc * __kf_p0, struct dp_peer * __kf_p1) {
    (dp_monitor_peer_reset_stats)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_peer_tx_capture_filter_check(struct dp_pdev * __kf_p0, struct dp_peer * __kf_p1) {
    (dp_monitor_peer_tx_capture_filter_check)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_print_pdev_rx_mon_stats(struct dp_pdev * __kf_p0) {
    (dp_monitor_print_pdev_rx_mon_stats)(__kf_p0);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_process(struct dp_soc * __kf_p0, struct dp_intr * __kf_p1, uint32_t __kf_p2, uint32_t __kf_p3) {
    return (dp_monitor_process)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_reap_timer_deinit(struct dp_soc * __kf_p0) {
    (dp_monitor_reap_timer_deinit)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_reap_timer_init(struct dp_soc * __kf_p0) {
    (dp_monitor_reap_timer_init)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_reap_timer_start(struct dp_soc * __kf_p0, enum cdp_mon_reap_source __kf_p1) {
    return (dp_monitor_reap_timer_start)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_reap_timer_suspend(struct dp_soc * __kf_p0) {
    (dp_monitor_reap_timer_suspend)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_set_atf_stats_enable(struct dp_pdev * __kf_p0, bool __kf_p1) {
    (dp_monitor_set_atf_stats_enable)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_set_bpr_enable(struct dp_pdev * __kf_p0, uint32_t __kf_p1) {
    return (dp_monitor_set_bpr_enable)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_set_bsscolor(struct dp_pdev * __kf_p0, uint8_t __kf_p1) {
    (dp_monitor_set_bsscolor)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_set_chan_band(struct dp_vdev * __kf_p0, enum reg_wifi_band __kf_p1) {
    (dp_monitor_set_chan_band)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_set_chan_freq(struct dp_vdev * __kf_p0, qdf_freq_t __kf_p1) {
    (dp_monitor_set_chan_freq)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_set_chan_num(struct dp_vdev * __kf_p0, int __kf_p1) {
    (dp_monitor_set_chan_num)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_set_filter_neigh_peers(struct dp_pdev * __kf_p0, bool __kf_p1) {
    return (dp_monitor_set_filter_neigh_peers)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_tx_capture_debugfs_init(struct dp_pdev * __kf_p0) {
    return (dp_monitor_tx_capture_debugfs_init)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_update_mac_vdev_map(struct dp_vdev * __kf_p0) {
    (dp_monitor_update_mac_vdev_map)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_vdev_attach(struct dp_vdev * __kf_p0) {
    return (dp_monitor_vdev_attach)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_vdev_delete(struct dp_soc * __kf_p0, struct dp_vdev * __kf_p1) {
    (dp_monitor_vdev_delete)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_vdev_detach(struct dp_vdev * __kf_p0) {
    return (dp_monitor_vdev_detach)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_vdev_register_osif(struct dp_vdev * __kf_p0, struct ol_txrx_ops * __kf_p1) {
    (dp_monitor_vdev_register_osif)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_vdev_set_monitor_mode_buf_rings(struct dp_pdev * __kf_p0) {
    return (dp_monitor_vdev_set_monitor_mode_buf_rings)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_vdev_timer_init(struct dp_soc * __kf_p0) {
    (dp_monitor_vdev_timer_init)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_vdev_timer_start(struct dp_soc * __kf_p0) {
    (dp_monitor_vdev_timer_start)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_pdev_clear_tx_delay_stats(struct dp_soc * __kf_p0) {
    (dp_pdev_clear_tx_delay_stats)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_pdev_htt_stats_dbgfs_deinit(struct dp_pdev * __kf_p0) {
    (dp_pdev_htt_stats_dbgfs_deinit)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c4_dp_pdev_htt_stats_dbgfs_init(struct dp_pdev * __kf_p0) {
    return (dp_pdev_htt_stats_dbgfs_init)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_pdev_print_tx_delay_stats(struct dp_soc * __kf_p0) {
    (dp_pdev_print_tx_delay_stats)(__kf_p0);
}

struct cdp_pdev * __kabi_wrap_qca_cld3_wcn7750_c4_dp_pdev_to_cdp_pdev(struct dp_pdev * __kf_p0) {
    return (dp_pdev_to_cdp_pdev)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_peer_3_link_tx_flow_info_deinit(struct dp_peer * __kf_p0) {
    (dp_peer_3_link_tx_flow_info_deinit)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_peer_3_link_tx_flow_info_init(struct dp_peer * __kf_p0) {
    (dp_peer_3_link_tx_flow_info_init)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_peer_defrag_rx_tids_deinit(struct dp_txrx_peer * __kf_p0) {
    (dp_peer_defrag_rx_tids_deinit)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_peer_defrag_rx_tids_init(struct dp_txrx_peer * __kf_p0) {
    (dp_peer_defrag_rx_tids_init)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c4_dp_peer_delay_stats_ctx_alloc(struct dp_soc * __kf_p0, struct dp_txrx_peer * __kf_p1) {
    return (dp_peer_delay_stats_ctx_alloc)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_peer_delay_stats_ctx_clr(struct dp_txrx_peer * __kf_p0) {
    (dp_peer_delay_stats_ctx_clr)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_peer_delay_stats_ctx_dealloc(struct dp_soc * __kf_p0, struct dp_txrx_peer * __kf_p1) {
    (dp_peer_delay_stats_ctx_dealloc)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_peer_delete_ast_entries(struct dp_soc * __kf_p0, struct dp_peer * __kf_p1) {
    (dp_peer_delete_ast_entries)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c4_dp_peer_get_ref(struct dp_soc * __kf_p0, struct dp_peer * __kf_p1, enum dp_mod_id __kf_p2) {
    return (dp_peer_get_ref)(__kf_p0, __kf_p1, __kf_p2);
}

struct dp_peer * __kabi_wrap_qca_cld3_wcn7750_c4_dp_peer_get_ref_by_id(struct dp_soc * __kf_p0, uint16_t __kf_p1, enum dp_mod_id __kf_p2) {
    return (dp_peer_get_ref_by_id)(__kf_p0, __kf_p1, __kf_p2);
}

struct dp_peer * __kabi_wrap_qca_cld3_wcn7750_c4_dp_peer_get_tgt_peer_hash_find(struct dp_soc * __kf_p0, uint8_t * __kf_p1, int __kf_p2, uint8_t __kf_p3, enum dp_mod_id __kf_p4) {
    return (dp_peer_get_tgt_peer_hash_find)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

struct dp_peer * __kabi_wrap_qca_cld3_wcn7750_c4_dp_peer_hash_find_wrapper(struct dp_soc * __kf_p0, struct cdp_peer_info * __kf_p1, enum dp_mod_id __kf_p2) {
    return (dp_peer_hash_find_wrapper)(__kf_p0, __kf_p1, __kf_p2);
}

bool __kabi_wrap_qca_cld3_wcn7750_c4_dp_peer_is_primary_link_peer(struct dp_peer * __kf_p0) {
    return (dp_peer_is_primary_link_peer)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c4_dp_peer_jitter_stats_ctx_alloc(struct dp_pdev * __kf_p0, struct dp_txrx_peer * __kf_p1) {
    return (dp_peer_jitter_stats_ctx_alloc)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_peer_jitter_stats_ctx_clr(struct dp_txrx_peer * __kf_p0) {
    (dp_peer_jitter_stats_ctx_clr)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_peer_jitter_stats_ctx_dealloc(struct dp_pdev * __kf_p0, struct dp_txrx_peer * __kf_p1) {
    (dp_peer_jitter_stats_ctx_dealloc)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_peer_mec_flush_entries(struct dp_soc * __kf_p0) {
    (dp_peer_mec_flush_entries)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_peer_mlo_delete(struct dp_peer * __kf_p0) {
    (dp_peer_mlo_delete)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_peer_reset_flowq_map(struct dp_peer * __kf_p0) {
    (dp_peer_reset_flowq_map)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_peer_rx_bufq_resources_deinit(struct dp_txrx_peer * __kf_p0) {
    (dp_peer_rx_bufq_resources_deinit)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_peer_rx_bufq_resources_init(struct dp_txrx_peer * __kf_p0) {
    (dp_peer_rx_bufq_resources_init)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_peer_rx_reo_shared_qaddr_delete(struct dp_soc * __kf_p0, struct dp_peer * __kf_p1) {
    (dp_peer_rx_reo_shared_qaddr_delete)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c4_dp_peer_sawf_ctx_alloc(struct dp_soc * __kf_p0, struct dp_peer * __kf_p1) {
    return (dp_peer_sawf_ctx_alloc)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c4_dp_peer_sawf_ctx_free(struct dp_soc * __kf_p0, struct dp_peer * __kf_p1) {
    return (dp_peer_sawf_ctx_free)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c4_dp_peer_sawf_stats_ctx_alloc(struct dp_soc * __kf_p0, struct dp_txrx_peer * __kf_p1) {
    return (dp_peer_sawf_stats_ctx_alloc)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c4_dp_peer_sawf_stats_ctx_free(struct dp_soc * __kf_p0, struct dp_txrx_peer * __kf_p1) {
    return (dp_peer_sawf_stats_ctx_free)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_peer_unmap_track_cookie_init(struct dp_soc * __kf_p0, struct dp_peer * __kf_p1) {
    (dp_peer_unmap_track_cookie_init)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_peer_unmap_track_resume(struct dp_soc * __kf_p0) {
    (dp_peer_unmap_track_resume)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_peer_unmap_track_suspend(struct dp_soc * __kf_p0) {
    (dp_peer_unmap_track_suspend)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_peer_unmap_track_update(struct dp_soc * __kf_p0, struct dp_peer * __kf_p1) {
    (dp_peer_unmap_track_update)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_peer_update_state(struct dp_soc * __kf_p0, struct dp_peer * __kf_p1, enum dp_peer_state __kf_p2) {
    (dp_peer_update_state)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_print_global_desc_count(void) {
    (dp_print_global_desc_count)();
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_print_tso_stats(struct dp_soc * __kf_p0, enum qdf_stats_verbosity_level __kf_p1) {
    (dp_print_tso_stats)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_print_vdev_mlo_mcast_tx_stats(struct dp_vdev * __kf_p0) {
    (dp_print_vdev_mlo_mcast_tx_stats)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_release_link_peers_ref(struct dp_mld_link_peers * __kf_p0, enum dp_mod_id __kf_p1) {
    (dp_release_link_peers_ref)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_runtime_deinit(void) {
    (dp_runtime_deinit)();
}

int32_t __kabi_wrap_qca_cld3_wcn7750_c4_dp_runtime_get_refcount(struct dp_soc * __kf_p0) {
    return (dp_runtime_get_refcount)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_runtime_init(struct dp_soc * __kf_p0) {
    (dp_runtime_init)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_buffers_lt_replenish_simple(struct dp_soc * __kf_p0, uint32_t __kf_p1, struct dp_srng * __kf_p2, struct rx_desc_pool * __kf_p3, bool __kf_p4) {
    (dp_rx_buffers_lt_replenish_simple)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_mon_buf_refill(struct dp_intr * __kf_p0) {
    return (dp_rx_mon_buf_refill)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_nbuf_free(qdf_nbuf_t __kf_p0) {
    (dp_rx_nbuf_free)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_wbm_sg_list_reset(struct dp_soc * __kf_p0) {
    (dp_rx_wbm_sg_list_reset)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_set_peer_isolation(struct dp_txrx_peer * __kf_p0, bool __kf_p1) {
    (dp_set_peer_isolation)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_set_rtpm_tput_policy_requirement(struct cdp_soc_t * __kf_p0, bool __kf_p1) {
    (dp_set_rtpm_tput_policy_requirement)(__kf_p0, __kf_p1);
}

enum QDF_GLOBAL_MODE __kabi_wrap_qca_cld3_wcn7750_c4_dp_soc_get_con_mode(struct dp_soc * __kf_p0) {
    return (dp_soc_get_con_mode)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_soc_iterate_peer(struct dp_soc * __kf_p0, void (*__kf_p1)(struct dp_soc *, struct dp_peer *, void *), void * __kf_p2, enum dp_mod_id __kf_p3) {
    (dp_soc_iterate_peer)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_soc_reset_dpdk_intr_mask(struct dp_soc * __kf_p0) {
    (dp_soc_reset_dpdk_intr_mask)(__kf_p0);
}

struct cdp_soc * __kabi_wrap_qca_cld3_wcn7750_c4_dp_soc_to_cdp_soc(struct dp_soc * __kf_p0) {
    return (dp_soc_to_cdp_soc)(__kf_p0);
}

struct cdp_soc_t * __kabi_wrap_qca_cld3_wcn7750_c4_dp_soc_to_cdp_soc_t(struct dp_soc * __kf_p0) {
    return (dp_soc_to_cdp_soc_t)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c4_dp_soc_umac_reset_deinit(struct cdp_soc_t * __kf_p0, uint8_t __kf_p1) {
    return (dp_soc_umac_reset_deinit)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c4_dp_soc_umac_reset_init(struct cdp_soc_t * __kf_p0) {
    return (dp_soc_umac_reset_init)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_srng_configure_nf_interrupt_thresholds(struct dp_soc * __kf_p0, struct hal_srng_params * __kf_p1, int __kf_p2) {
    (dp_srng_configure_nf_interrupt_thresholds)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_qca_cld3_wcn7750_c4_dp_srng_find_ring_in_mask(int __kf_p0, uint8_t * __kf_p1) {
    return (dp_srng_find_ring_in_mask)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qca_cld3_wcn7750_c4_dp_srng_get_cpu(void) {
    return (dp_srng_get_cpu)();
}

uint8_t * __kabi_wrap_qca_cld3_wcn7750_c4_dp_srng_get_near_full_irq_mask(struct dp_soc * __kf_p0, enum hal_ring_type __kf_p1, int __kf_p2) {
    return (dp_srng_get_near_full_irq_mask)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_srng_msi2_setup(struct dp_soc * __kf_p0, struct hal_srng_params * __kf_p1, int __kf_p2, int __kf_p3, int __kf_p4) {
    (dp_srng_msi2_setup)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_srng_set_msi2_ring_params(struct dp_soc * __kf_p0, struct hal_srng_params * __kf_p1, qdf_dma_addr_t __kf_p2, uint32_t __kf_p3) {
    (dp_srng_set_msi2_ring_params)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

bool __kabi_wrap_qca_cld3_wcn7750_c4_dp_tx_desc_thresh_reached(struct cdp_soc_t * __kf_p0, uint8_t __kf_p1) {
    return (dp_tx_desc_thresh_reached)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_tx_me_exit(struct dp_pdev * __kf_p0) {
    (dp_tx_me_exit)(__kf_p0);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c4_dp_tx_mon_buf_refill(struct dp_intr * __kf_p0) {
    return (dp_tx_mon_buf_refill)(__kf_p0);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c4_dp_tx_mon_process(struct dp_soc * __kf_p0, struct dp_intr * __kf_p1, uint32_t __kf_p2, uint32_t __kf_p3) {
    return (dp_tx_mon_process)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c4_dp_tx_pdev_init(struct dp_pdev * __kf_p0) {
    return (dp_tx_pdev_init)(__kf_p0);
}

qdf_nbuf_t __kabi_wrap_qca_cld3_wcn7750_c4_dp_tx_send_passthru(struct cdp_soc_t * __kf_p0, uint8_t __kf_p1, qdf_nbuf_t __kf_p2) {
    return (dp_tx_send_passthru)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_txrx_clear_tso_stats(struct dp_soc * __kf_p0) {
    (dp_txrx_clear_tso_stats)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c4_dp_umac_reset_stats_print(struct dp_soc * __kf_p0) {
    return (dp_umac_reset_stats_print)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c4_dp_vdev_get_ref(struct dp_soc * __kf_p0, struct dp_vdev * __kf_p1, enum dp_mod_id __kf_p2) {
    return (dp_vdev_get_ref)(__kf_p0, __kf_p1, __kf_p2);
}

struct dp_vdev * __kabi_wrap_qca_cld3_wcn7750_c4_dp_vdev_get_ref_by_id(struct dp_soc * __kf_p0, uint8_t __kf_p1, enum dp_mod_id __kf_p2) {
    return (dp_vdev_get_ref_by_id)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_vdev_iterate_peer(struct dp_vdev * __kf_p0, void (*__kf_p1)(struct dp_soc *, struct dp_peer *, void *), void * __kf_p2, enum dp_mod_id __kf_p3) {
    (dp_vdev_iterate_peer)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_vdev_iterate_peer_lock_safe(struct dp_vdev * __kf_p0, void (*__kf_p1)(struct dp_soc *, struct dp_peer *, void *), void * __kf_p2, enum dp_mod_id __kf_p3) {
    (dp_vdev_iterate_peer_lock_safe)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_wds_ext_peer_init(struct dp_txrx_peer * __kf_p0) {
    (dp_wds_ext_peer_init)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c4_hal_dmac_cmn_src_rxbuf_ring_get(hal_soc_handle_t __kf_p0) {
    return (hal_dmac_cmn_src_rxbuf_ring_get)(__kf_p0);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c4_hal_get_idle_link_bm_id(hal_soc_handle_t __kf_p0, uint8_t __kf_p1) {
    return (hal_get_idle_link_bm_id)(__kf_p0, __kf_p1);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c4_hal_get_link_desc_align(hal_soc_handle_t __kf_p0) {
    return (hal_get_link_desc_align)(__kf_p0);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c4_hal_get_link_desc_size(hal_soc_handle_t __kf_p0) {
    return (hal_get_link_desc_size)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_hal_get_tqm_offset(hal_soc_handle_t __kf_p0, uint64_t * __kf_p1) {
    (hal_get_tqm_offset)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_hal_get_tsf2_offset(hal_soc_handle_t __kf_p0, uint8_t __kf_p1, uint64_t * __kf_p2) {
    (hal_get_tsf2_offset)(__kf_p0, __kf_p1, __kf_p2);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c4_hal_idle_scatter_buf_num_entries(hal_soc_handle_t __kf_p0, uint32_t __kf_p1) {
    return (hal_idle_scatter_buf_num_entries)(__kf_p0, __kf_p1);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c4_hal_reo_enable_pn_in_dest(hal_soc_handle_t __kf_p0) {
    return (hal_reo_enable_pn_in_dest)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_hal_reo_set_err_dst_remap(hal_soc_handle_t __kf_p0) {
    (hal_reo_set_err_dst_remap)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_hal_reo_setup(hal_soc_handle_t __kf_p0, void * __kf_p1, int __kf_p2) {
    (hal_reo_setup)(__kf_p0, __kf_p1, __kf_p2);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c4_hal_reo_shared_qaddr_setup(hal_soc_handle_t __kf_p0, struct reo_queue_ref_table * __kf_p1) {
    return (hal_reo_shared_qaddr_setup)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_hal_rx_get_tlv_size(hal_soc_handle_t __kf_p0, uint16_t * __kf_p1, uint16_t * __kf_p2) {
    (hal_rx_get_tlv_size)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_hal_set_link_desc_addr(hal_soc_handle_t __kf_p0, void * __kf_p1, uint32_t __kf_p2, qdf_dma_addr_t __kf_p3, uint8_t __kf_p4) {
    (hal_set_link_desc_addr)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_hal_setup_link_idle_list(hal_soc_handle_t __kf_p0, unsigned long long *__kf_p1, void * *__kf_p2, uint32_t __kf_p3, uint32_t __kf_p4, uint32_t __kf_p5, uint32_t __kf_p6) {
    (hal_setup_link_idle_list)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5, __kf_p6);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_hal_srng_access_end_unlocked(void * __kf_p0, hal_ring_handle_t __kf_p1) {
    (hal_srng_access_end_unlocked)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qca_cld3_wcn7750_c4_hal_srng_access_start_unlocked(hal_soc_handle_t __kf_p0, hal_ring_handle_t __kf_p1) {
    return (hal_srng_access_start_unlocked)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c4_hal_srng_is_near_full_irq_supported(hal_soc_handle_t __kf_p0, int __kf_p1, int __kf_p2) {
    return (hal_srng_is_near_full_irq_supported)(__kf_p0, __kf_p1, __kf_p2);
}

void * __kabi_wrap_qca_cld3_wcn7750_c4_hal_srng_src_get_next(void * __kf_p0, hal_ring_handle_t __kf_p1) {
    return (hal_srng_src_get_next)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_hal_tx_init_data_ring(hal_soc_handle_t __kf_p0, hal_ring_handle_t __kf_p1) {
    (hal_tx_init_data_ring)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_hal_tx_set_tidmap_prty(hal_soc_handle_t __kf_p0, uint8_t __kf_p1) {
    (hal_tx_set_tidmap_prty)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_hal_tx_update_dscp_tid(hal_soc_handle_t __kf_p0, uint8_t __kf_p1, uint8_t __kf_p2, uint8_t __kf_p3) {
    (hal_tx_update_dscp_tid)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_hif_get_cmem_info(struct hif_opaque_softc * __kf_p0, uint64_t * __kf_p1, uint64_t * __kf_p2) {
    (hif_get_cmem_info)(__kf_p0, __kf_p1, __kf_p2);
}

void * __kabi_wrap_qca_cld3_wcn7750_c4_hif_get_hal_handle(struct hif_opaque_softc * __kf_p0) {
    return (hif_get_hal_handle)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c4_pld_get_enable_intx(struct device * __kf_p0) {
    return (pld_get_enable_intx)(__kf_p0);
}

int32_t __kabi_wrap_qca_cld3_wcn7750_c4_qdf_atomic_dec_and_test(qdf_atomic_t * __kf_p0) {
    return (qdf_atomic_dec_and_test)(__kf_p0);
}

int32_t __kabi_wrap_qca_cld3_wcn7750_c4_qdf_atomic_dec_return(qdf_atomic_t * __kf_p0) {
    return (qdf_atomic_dec_return)(__kf_p0);
}

uint64_t __kabi_wrap_qca_cld3_wcn7750_c4_qdf_do_div(uint64_t __kf_p0, uint32_t __kf_p1) {
    return (qdf_do_div)(__kf_p0, __kf_p1);
}

unsigned int __kabi_wrap_qca_cld3_wcn7750_c4_qdf_get_hweight32(unsigned int __kf_p0) {
    return (qdf_get_hweight32)(__kf_p0);
}

qdf_nbuf_t __kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_next(qdf_nbuf_t __kf_p0) {
    return (qdf_nbuf_next)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_ssr_register_region(void) {
    (qdf_nbuf_ssr_register_region)();
}

void __kabi_wrap_qca_cld3_wcn7750_c4_qdf_nbuf_ssr_unregister_region(void) {
    (qdf_nbuf_ssr_unregister_region)();
}

bool __kabi_wrap_qca_cld3_wcn7750_c4_wlan_cfg_get_local_pkt_capture(struct wlan_cfg_dp_soc_ctxt * __kf_p0) {
    return (wlan_cfg_get_local_pkt_capture)(__kf_p0);
}

/* TU dp_main | 198 static-inline wrappers | 0 asm helpers | tracepoints=false */
