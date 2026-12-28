/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c0::wlan_hdd_he */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_main.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/os_if/sync/inc/osif_sync.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/wma/inc/wma_he.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/spatial_reuse/dispatcher/inc/spatial_reuse_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/inc/cdp_txrx_host_stats.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/cmn_services/policy_mgr/src/wlan_policy_mgr_i.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_object_manager.h"

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_cdp_clear_pdev_obss_pd_stats(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, struct cdp_txrx_stats_req * __kf_p2) {
    return (cdp_clear_pdev_obss_pd_stats)(__kf_p0, __kf_p1, __kf_p2);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_cdp_get_pdev_obss_pd_stats(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, struct cdp_pdev_obss_pd_stats_tlv * __kf_p2, struct cdp_txrx_stats_req * __kf_p3) {
    return (cdp_get_pdev_obss_pd_stats)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_cfg_get_enable_ul_mimo(struct wlan_objmgr_psoc * __kf_p0, uint8_t * __kf_p1) {
    return (ucfg_mlme_cfg_get_enable_ul_mimo)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_cfg_get_enable_ul_ofdm(struct wlan_objmgr_psoc * __kf_p0, uint8_t * __kf_p1) {
    return (ucfg_mlme_cfg_get_enable_ul_ofdm)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_cfg_get_he_ul_mumimo(struct wlan_objmgr_psoc * __kf_p0, uint32_t * __kf_p1) {
    return (ucfg_mlme_cfg_get_he_ul_mumimo)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_cfg_set_he_ul_mumimo(struct wlan_objmgr_psoc * __kf_p0, uint32_t __kf_p1) {
    return (ucfg_mlme_cfg_set_he_ul_mumimo)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c0_ucfg_mlme_update_tgt_he_cap(struct wlan_objmgr_psoc * __kf_p0, struct wma_tgt_cfg * __kf_p1) {
    return (ucfg_mlme_update_tgt_he_cap)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c0_wlan_vdev_mlme_get_he_spr_enabled(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_mlme_get_he_spr_enabled)(__kf_p0);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c0_wlan_vdev_mlme_get_non_srg_pd_offset(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_mlme_get_non_srg_pd_offset)(__kf_p0);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c0_wlan_vdev_mlme_get_sr_ctrl(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_mlme_get_sr_ctrl)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_wlan_vdev_mlme_get_srg_pd_offset(struct wlan_objmgr_vdev * __kf_p0, uint8_t * __kf_p1, uint8_t * __kf_p2) {
    (wlan_vdev_mlme_get_srg_pd_offset)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_wlan_vdev_mlme_set_pd_threshold_present(struct wlan_objmgr_vdev * __kf_p0, bool __kf_p1) {
    (wlan_vdev_mlme_set_pd_threshold_present)(__kf_p0, __kf_p1);
}

/* TU wlan_hdd_he | 12 static-inline wrappers | 0 asm helpers | tracepoints=false */
