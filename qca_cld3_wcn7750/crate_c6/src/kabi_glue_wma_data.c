/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c6::wma_data */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/wma/inc/wma.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/fw-api/fw/enet.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/mac/src/sys/common/inc/wlan_qct_sys.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/inc/cdp_txrx_tx_throttle.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/mac/src/pe/lim/lim_session_utils.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/utils/fwlog/dbglog_host.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/bmi/inc/ol_fw.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/wma/inc/wma_internal.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/inc/cdp_txrx_flow_ctrl_legacy.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/inc/cdp_txrx_misc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/inc/cdp_txrx_peer_ops.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/inc/cdp_txrx_cfg.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/inc/cdp_txrx_stats.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/cmn_services/policy_mgr/inc/wlan_policy_mgr_ucfg.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/pmo/dispatcher/inc/wlan_pmo_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/global_umac_dispatcher/lmac_if/inc/wlan_lmac_if_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/cp_stats/dispatcher/inc/wlan_cp_stats_mc_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/connection_mgr/dispatcher/inc/wlan_cm_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/pkt_capture/dispatcher/inc/wlan_pkt_capture_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/wma/src/wma_eht.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlo_mgr/inc/wlan_mlo_mgr_sta.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/fw_offload/core/inc/wlan_fw_offload_main.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/target_if/fw_offload/inc/target_if_fwol.h"

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c6_cdp_display_stats(ol_txrx_soc_handle __kf_p0, uint16_t __kf_p1, enum qdf_stats_verbosity_level __kf_p2) {
    return (cdp_display_stats)(__kf_p0, __kf_p1, __kf_p2);
}

struct cdp_cfg * __kabi_wrap_qca_cld3_wcn7750_c6_cdp_get_ctrl_pdev_from_vdev(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1) {
    return (cdp_get_ctrl_pdev_from_vdev)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_cdp_hl_tdls_flag_reset(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, bool __kf_p2) {
    (cdp_hl_tdls_flag_reset)(__kf_p0, __kf_p1, __kf_p2);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c6_cdp_mgmt_tx_cb_set(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, uint8_t __kf_p2, void (*__kf_p3)(void *, struct sk_buff *, int), void (*__kf_p4)(void *, struct sk_buff *, int), void * __kf_p5) {
    return (cdp_mgmt_tx_cb_set)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_cdp_peer_unmap_sync_cb_set(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, QDF_STATUS (*__kf_p2)(unsigned char, unsigned int, unsigned short *)) {
    (cdp_peer_unmap_sync_cb_set)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_cdp_throttle_init_period(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, int __kf_p2, uint8_t * __kf_p3) {
    (cdp_throttle_init_period)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_cdp_throttle_set_level(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, int __kf_p2) {
    (cdp_throttle_set_level)(__kf_p0, __kf_p1, __kf_p2);
}

qdf_nbuf_t __kabi_wrap_qca_cld3_wcn7750_c6_cdp_tx_non_std(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, enum ol_tx_spec __kf_p2, qdf_nbuf_t __kf_p3) {
    return (cdp_tx_non_std)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_qdf_copy_macaddr(struct qdf_mac_addr * __kf_p0, const struct qdf_mac_addr * __kf_p1) {
    (qdf_copy_macaddr)(__kf_p0, __kf_p1);
}

uint64_t __kabi_wrap_qca_cld3_wcn7750_c6_qdf_do_div_rem(uint64_t __kf_p0, uint32_t __kf_p1) {
    return (qdf_do_div_rem)(__kf_p0, __kf_p1);
}

uint8_t * __kabi_wrap_qca_cld3_wcn7750_c6_qdf_nbuf_push_head(qdf_nbuf_t __kf_p0, qdf_size_t __kf_p1) {
    return (qdf_nbuf_push_head)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c6_ucfg_pkt_capture_mgmt_tx(struct wlan_objmgr_pdev * __kf_p0, qdf_nbuf_t __kf_p1, uint16_t __kf_p2, uint8_t __kf_p3) {
    (ucfg_pkt_capture_mgmt_tx)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

/* TU wma_data | 12 static-inline wrappers | 0 asm helpers | tracepoints=false */
