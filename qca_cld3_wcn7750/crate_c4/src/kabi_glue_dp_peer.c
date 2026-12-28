/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c4::dp_peer */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_types.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_lock.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hal/wifi3.0/hal_hw_headers.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_htt.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_internal.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_peer.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_rx_defrag.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_rx.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/monitor/dp_mon.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/regulatory/core/src/reg_services_common.h"

bool __kabi_wrap_qca_cld3_wcn7750_c4_REG_IS_6GHZ_FREQ(uint16_t __kf_p0) {
    return (REG_IS_6GHZ_FREQ)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_add_entry_write_list(struct dp_soc * __kf_p0, struct dp_peer * __kf_p1, uint32_t __kf_p2) {
    (add_entry_write_list)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_cfg_event_record_peer_map_unmap_evt(struct dp_soc * __kf_p0, enum dp_cfg_event_type __kf_p1, struct dp_peer * __kf_p2, uint8_t * __kf_p3, uint8_t __kf_p4, uint16_t __kf_p5, uint16_t __kf_p6, uint16_t __kf_p7, uint8_t __kf_p8) {
    (dp_cfg_event_record_peer_map_unmap_evt)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5, __kf_p6, __kf_p7, __kf_p8);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_link_peer_del_mld_peer(struct dp_peer * __kf_p0) {
    (dp_link_peer_del_mld_peer)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c4_dp_log2_ceil(unsigned int __kf_p0) {
    return (dp_log2_ceil)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_mld_peer_deinit_link_peers_info(struct dp_peer * __kf_p0) {
    (dp_mld_peer_deinit_link_peers_info)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_peer_tid_peer_id_update(struct dp_soc * __kf_p0, struct dp_peer * __kf_p1, uint16_t __kf_p2) {
    (dp_monitor_peer_tid_peer_id_update)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_monitor_peer_tx_cleanup(struct dp_vdev * __kf_p0, struct dp_peer * __kf_p1) {
    (dp_monitor_peer_tx_cleanup)(__kf_p0, __kf_p1);
}

int __kabi_wrap_qca_cld3_wcn7750_c4_dp_peer_find_mac_addr_cmp(union dp_align_mac_addr * __kf_p0, union dp_align_mac_addr * __kf_p1) {
    return (dp_peer_find_mac_addr_cmp)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c4_dp_peer_rx_reorder_queue_setup(struct dp_soc * __kf_p0, struct dp_peer * __kf_p1, uint32_t __kf_p2, uint32_t __kf_p3) {
    return (dp_peer_rx_reorder_queue_setup)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

bool __kabi_wrap_qca_cld3_wcn7750_c4_dp_peer_state_cmp(struct dp_peer * __kf_p0, enum dp_peer_state __kf_p1) {
    return (dp_peer_state_cmp)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_rx_reset_roaming_peer(struct dp_soc * __kf_p0, uint8_t __kf_p1, uint8_t * __kf_p2) {
    (dp_rx_reset_roaming_peer)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_dp_trigger_recovery(struct dp_soc * __kf_p0, enum qdf_hang_reason __kf_p1) {
    (dp_trigger_recovery)(__kf_p0, __kf_p1);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c4_hal_reo_shared_qaddr_is_enable(hal_soc_handle_t __kf_p0) {
    return (hal_reo_shared_qaddr_is_enable)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_hal_reo_shared_qaddr_write(hal_soc_handle_t __kf_p0, uint16_t __kf_p1, int __kf_p2, qdf_dma_addr_t __kf_p3) {
    (hal_reo_shared_qaddr_write)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

/* TU dp_peer | 15 static-inline wrappers | 0 asm helpers | tracepoints=false */
