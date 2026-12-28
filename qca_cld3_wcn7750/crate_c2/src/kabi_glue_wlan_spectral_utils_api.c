/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c2::wlan_spectral_utils_api */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/spectral/dispatcher/inc/wlan_spectral_utils_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/spectral/core/spectral_cmn_api_i.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/spectral/dispatcher/inc/wlan_spectral_tgt_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/cfg/inc/cfg_ucfg_api.h"

struct spectral_context * __kabi_wrap_qca_cld3_wcn7750_c2_spectral_get_spectral_ctx_from_psoc(struct wlan_objmgr_psoc * __kf_p0) {
    return (spectral_get_spectral_ctx_from_psoc)(__kf_p0);
}

struct spectral_context * __kabi_wrap_qca_cld3_wcn7750_c2_spectral_get_spectral_ctx_from_vdev(struct wlan_objmgr_vdev * __kf_p0) {
    return (spectral_get_spectral_ctx_from_vdev)(__kf_p0);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c2_wlan_pdev_nif_feat_ext_cap_get(struct wlan_objmgr_pdev * __kf_p0, uint32_t __kf_p1) {
    return (wlan_pdev_nif_feat_ext_cap_get)(__kf_p0, __kf_p1);
}

struct wlan_lmac_if_tx_ops * __kabi_wrap_qca_cld3_wcn7750_c2_wlan_psoc_get_lmac_if_txops(struct wlan_objmgr_psoc * __kf_p0) {
    return (wlan_psoc_get_lmac_if_txops)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_wlan_psoc_nif_feat_cap_clear(struct wlan_objmgr_psoc * __kf_p0, uint32_t __kf_p1) {
    (wlan_psoc_nif_feat_cap_clear)(__kf_p0, __kf_p1);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c2_wlan_psoc_nif_feat_cap_get(struct wlan_objmgr_psoc * __kf_p0, uint32_t __kf_p1) {
    return (wlan_psoc_nif_feat_cap_get)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_wlan_psoc_nif_feat_cap_set(struct wlan_objmgr_psoc * __kf_p0, uint32_t __kf_p1) {
    (wlan_psoc_nif_feat_cap_set)(__kf_p0, __kf_p1);
}

struct wlan_channel * __kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_mlme_get_des_chan(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_mlme_get_des_chan)(__kf_p0);
}

/* TU wlan_spectral_utils_api | 8 static-inline wrappers | 0 asm helpers | tracepoints=false */
