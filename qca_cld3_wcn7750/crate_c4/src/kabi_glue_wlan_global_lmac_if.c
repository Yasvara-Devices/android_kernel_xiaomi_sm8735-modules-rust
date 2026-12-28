/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c4::wlan_global_lmac_if */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_mem.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/global_umac_dispatcher/lmac_if/inc/wlan_lmac_if_def.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/global_umac_dispatcher/lmac_if/inc/wlan_lmac_if_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/global_lmac_if/inc/wlan_global_lmac_if_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/spectral/dispatcher/inc/wlan_spectral_utils_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/mlme/psoc/inc/target_if_psoc_wake_lock.h"

struct wlan_lmac_if_rx_ops * __kabi_wrap_qca_cld3_wcn7750_c4_wlan_psoc_get_lmac_if_rxops(struct wlan_objmgr_psoc * __kf_p0) {
    return (wlan_psoc_get_lmac_if_rxops)(__kf_p0);
}

struct wlan_lmac_if_tx_ops * __kabi_wrap_qca_cld3_wcn7750_c4_wlan_psoc_get_lmac_if_txops(struct wlan_objmgr_psoc * __kf_p0) {
    return (wlan_psoc_get_lmac_if_txops)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_wlan_psoc_set_lmac_if_rxops(struct wlan_objmgr_psoc * __kf_p0, struct wlan_lmac_if_rx_ops * __kf_p1) {
    (wlan_psoc_set_lmac_if_rxops)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_wlan_psoc_set_lmac_if_txops(struct wlan_objmgr_psoc * __kf_p0, struct wlan_lmac_if_tx_ops * __kf_p1) {
    (wlan_psoc_set_lmac_if_txops)(__kf_p0, __kf_p1);
}

/* TU wlan_global_lmac_if | 4 static-inline wrappers | 0 asm helpers | tracepoints=false */
