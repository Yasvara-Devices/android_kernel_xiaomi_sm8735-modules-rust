/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c3::wlan_mlme_vdev_mgr_interface */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/mlme/core/inc/wlan_mlme_main.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/mlme/core/inc/wlan_mlme_vdev_mgr_interface.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/mac/src/pe/lim/lim_utils.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/wma/inc/wma.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/vdev_mgr/core/src/vdev_mgr_ops.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/psoc_mgr/dispatcher/inc/wlan_psoc_mlme_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/target_if/connection_mgr/inc/target_if_cm_roam_offload.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/target_if/wfa_config/inc/target_if_wfa_testcmd.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/umac/mlme/connection_mgr/utf/inc/cm_utf.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/target_if/connection_mgr/inc/target_if_cm_roam_event.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/wifi_pos/inc/wifi_pos_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/mac/src/pe/lim/lim_mlo.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlo_mgr/inc/wlan_mlo_mgr_sta.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/target_if/mlme/inc/target_if_mlme.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/cp_stats/dispatcher/inc/wlan_cp_stats_mc_tgt_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/umac/mlme/sap/ll_sap/dispatcher/inc/wlan_ll_sap_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/nan/dispatcher/inc/wlan_nan_api_i.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/tdls/dispatcher/inc/wlan_tdls_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/p2p/dispatcher/inc/wlan_p2p_api.h"

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c3_cm_ext_hdl_create(struct wlan_objmgr_vdev * __kf_p0, cm_ext_t ** __kf_p1) {
    return (cm_ext_hdl_create)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c3_cm_ext_hdl_destroy(struct wlan_objmgr_vdev * __kf_p0, cm_ext_t * __kf_p1) {
    return (cm_ext_hdl_destroy)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c3_cm_handle_reassoc_req(struct wlan_objmgr_vdev * __kf_p0, struct wlan_cm_vdev_reassoc_req * __kf_p1) {
    return (cm_handle_reassoc_req)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c3_cm_handle_roam_start(struct wlan_objmgr_vdev * __kf_p0, struct wlan_cm_roam_req * __kf_p1) {
    return (cm_handle_roam_start)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c3_cm_utf_set_mlme_ops(struct mlme_ext_ops * __kf_p0) {
    (cm_utf_set_mlme_ops)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c3_qdf_atomic_init(qdf_atomic_t * __kf_p0) {
    return (qdf_atomic_init)(__kf_p0);
}

struct wlan_lmac_if_tx_ops * __kabi_wrap_qca_cld3_wcn7750_c3_wlan_psoc_get_lmac_if_txops(struct wlan_objmgr_psoc * __kf_p0) {
    return (wlan_psoc_get_lmac_if_txops)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c3_wlan_vdev_mlme_get_he_spr_enabled(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_mlme_get_he_spr_enabled)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c3_wlan_vdev_mlme_is_sr_disable_due_conc(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_mlme_is_sr_disable_due_conc)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c3_wlan_vdev_mlme_set_he_spr_enabled(struct wlan_objmgr_vdev * __kf_p0, bool __kf_p1) {
    (wlan_vdev_mlme_set_he_spr_enabled)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c3_wlan_vdev_mlme_set_non_srg_pd_offset(struct wlan_objmgr_vdev * __kf_p0, uint8_t __kf_p1) {
    (wlan_vdev_mlme_set_non_srg_pd_offset)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c3_wlan_vdev_mlme_set_sr_ctrl(struct wlan_objmgr_vdev * __kf_p0, uint8_t __kf_p1) {
    (wlan_vdev_mlme_set_sr_ctrl)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c3_wlan_vdev_mlme_set_sr_disable_due_conc(struct wlan_objmgr_vdev * __kf_p0, bool __kf_p1) {
    (wlan_vdev_mlme_set_sr_disable_due_conc)(__kf_p0, __kf_p1);
}

/* TU wlan_mlme_vdev_mgr_interface | 13 static-inline wrappers | 0 asm helpers | tracepoints=false */
