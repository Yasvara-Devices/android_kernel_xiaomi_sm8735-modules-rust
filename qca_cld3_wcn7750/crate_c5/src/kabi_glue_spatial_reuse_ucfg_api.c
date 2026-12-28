/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c5::spatial_reuse_ucfg_api */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_trace.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/spatial_reuse/dispatcher/inc/spatial_reuse_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/cmn_services/policy_mgr/inc/wlan_policy_mgr_api.h"

bool __kabi_wrap_qca_cld3_wcn7750_c5_wlan_vdev_mlme_get_he_spr_enabled(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_mlme_get_he_spr_enabled)(__kf_p0);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c5_wlan_vdev_mlme_get_non_srg_pd_offset(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_mlme_get_non_srg_pd_offset)(__kf_p0);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c5_wlan_vdev_mlme_get_sr_ctrl(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_mlme_get_sr_ctrl)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c5_wlan_vdev_mlme_is_sr_disable_due_conc(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_mlme_is_sr_disable_due_conc)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c5_wlan_vdev_mlme_is_sr_prohibit_en(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_mlme_is_sr_prohibit_en)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_wlan_vdev_mlme_set_he_spr_enabled(struct wlan_objmgr_vdev * __kf_p0, bool __kf_p1) {
    (wlan_vdev_mlme_set_he_spr_enabled)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_wlan_vdev_mlme_set_non_srg_pd_offset(struct wlan_objmgr_vdev * __kf_p0, uint8_t __kf_p1) {
    (wlan_vdev_mlme_set_non_srg_pd_offset)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_wlan_vdev_mlme_set_sr_ctrl(struct wlan_objmgr_vdev * __kf_p0, uint8_t __kf_p1) {
    (wlan_vdev_mlme_set_sr_ctrl)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_wlan_vdev_mlme_set_sr_disable_due_conc(struct wlan_objmgr_vdev * __kf_p0, bool __kf_p1) {
    (wlan_vdev_mlme_set_sr_disable_due_conc)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_wlan_vdev_mlme_set_sr_prohibit_en(struct wlan_objmgr_vdev * __kf_p0, bool __kf_p1) {
    (wlan_vdev_mlme_set_sr_prohibit_en)(__kf_p0, __kf_p1);
}

/* TU spatial_reuse_ucfg_api | 10 static-inline wrappers | 0 asm helpers | tracepoints=false */
