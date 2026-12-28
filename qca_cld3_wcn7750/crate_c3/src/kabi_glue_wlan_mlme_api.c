/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c3::wlan_mlme_api */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/cfg/inc/cfg_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/mlme/core/inc/wlan_mlme_main.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/mlme/dispatcher/inc/wlan_mlme_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/wma/inc/wma_types.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/wma/inc/wma.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/wma/inc/wma_internal.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/cmn_services/policy_mgr/inc/wlan_policy_mgr_ucfg.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/vdev_mgr/dispatcher/inc/wlan_vdev_mgr_utils_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/psoc_mgr/dispatcher/inc/wlan_psoc_mlme_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/action_oui/core/inc/wlan_action_oui_main.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/vdev_mgr/dispatcher/inc/wlan_vdev_mgr_tgt_if_tx_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/wmi/inc/wmi_unified_vdev_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cp_stats/core/src/wlan_cp_stats_defs.h"

wmi_unified_t __kabi_wrap_qca_cld3_wcn7750_c3_get_wmi_unified_hdl_from_pdev(struct wlan_objmgr_pdev * __kf_p0) {
    return (get_wmi_unified_hdl_from_pdev)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c3_mlme_check_index_setparam(struct dev_set_param * __kf_p0, uint32_t __kf_p1, uint32_t __kf_p2, uint8_t __kf_p3, uint8_t __kf_p4) {
    return (mlme_check_index_setparam)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

uint16_t __kabi_wrap_qca_cld3_wcn7750_c3_target_if_res_cfg_get_num_max_mlo_link(struct target_psoc_info * __kf_p0) {
    return (target_if_res_cfg_get_num_max_mlo_link)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c3_target_is_multipass_sap(struct target_psoc_info * __kf_p0) {
    return (target_is_multipass_sap)(__kf_p0);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c3_target_psoc_get_mlo_sap_support_link(struct target_psoc_info * __kf_p0) {
    return (target_psoc_get_mlo_sap_support_link)(__kf_p0);
}

struct vdev_cp_stats * __kabi_wrap_qca_cld3_wcn7750_c3_wlan_cp_stats_get_vdev_stats_obj(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_cp_stats_get_vdev_stats_obj)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c3_wlan_cp_stats_vdev_obj_lock(struct vdev_cp_stats * __kf_p0) {
    (wlan_cp_stats_vdev_obj_lock)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c3_wlan_cp_stats_vdev_obj_unlock(struct vdev_cp_stats * __kf_p0) {
    (wlan_cp_stats_vdev_obj_unlock)(__kf_p0);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c3_wlan_mlme_get_mlo_sap_support_link(struct wlan_objmgr_psoc * __kf_p0) {
    return (wlan_mlme_get_mlo_sap_support_link)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c3_wlan_mlme_set_mlo_sap_support_link(struct wlan_objmgr_psoc * __kf_p0, uint8_t __kf_p1) {
    return (wlan_mlme_set_mlo_sap_support_link)(__kf_p0, __kf_p1);
}

enum wlan_phymode __kabi_wrap_qca_cld3_wcn7750_c3_wlan_peer_get_phymode(struct wlan_objmgr_peer * __kf_p0) {
    return (wlan_peer_get_phymode)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c3_wlan_peer_obj_lock(struct wlan_objmgr_peer * __kf_p0) {
    (wlan_peer_obj_lock)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c3_wlan_peer_obj_unlock(struct wlan_objmgr_peer * __kf_p0) {
    (wlan_peer_obj_unlock)(__kf_p0);
}

struct target_psoc_info * __kabi_wrap_qca_cld3_wcn7750_c3_wlan_psoc_get_tgt_if_handle(struct wlan_objmgr_psoc * __kf_p0) {
    return (wlan_psoc_get_tgt_if_handle)(__kf_p0);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c3_wlan_psoc_nif_fw_ext_cap_get(struct wlan_objmgr_psoc * __kf_p0, uint32_t __kf_p1) {
    return (wlan_psoc_nif_fw_ext_cap_get)(__kf_p0, __kf_p1);
}

struct wlan_objmgr_peer * __kabi_wrap_qca_cld3_wcn7750_c3_wlan_vdev_get_bsspeer(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_get_bsspeer)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c3_wma_get_mlo_sap_emlsr(struct wmi_unified * __kf_p0) {
    return (wma_get_mlo_sap_emlsr)(__kf_p0);
}

/* TU wlan_mlme_api | 17 static-inline wrappers | 0 asm helpers | tracepoints=false */
