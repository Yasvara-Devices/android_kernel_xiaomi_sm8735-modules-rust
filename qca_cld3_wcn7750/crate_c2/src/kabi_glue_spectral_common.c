/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c2::spectral_common */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/spectral/core/spectral_cmn_api_i.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/spectral/core/spectral_ol_api_i.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/spectral/dispatcher/inc/wlan_spectral_public_structs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/os_if/linux/spectral/inc/wlan_cfg80211_spectral.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/cfg/inc/cfg_ucfg_api.h"

void __kabi_wrap_qca_cld3_wcn7750_c2_qdf_mem_zero(void * __kf_p0, uint32_t __kf_p1) {
    (qdf_mem_zero)(__kf_p0, __kf_p1);
}

struct spectral_context * __kabi_wrap_qca_cld3_wcn7750_c2_spectral_get_spectral_ctx_from_pdev(struct wlan_objmgr_pdev * __kf_p0) {
    return (spectral_get_spectral_ctx_from_pdev)(__kf_p0);
}

WLAN_DEV_TYPE __kabi_wrap_qca_cld3_wcn7750_c2_wlan_objmgr_psoc_get_dev_type(struct wlan_objmgr_psoc * __kf_p0) {
    return (wlan_objmgr_psoc_get_dev_type)(__kf_p0);
}

uint8_t __kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_mlme_get_rxchainmask(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_mlme_get_rxchainmask)(__kf_p0);
}

/* TU spectral_common | 4 static-inline wrappers | 0 asm helpers | tracepoints=false */
