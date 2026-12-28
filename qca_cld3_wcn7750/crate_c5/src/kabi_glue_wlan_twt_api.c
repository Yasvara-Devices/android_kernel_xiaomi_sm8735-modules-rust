/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c5::wlan_twt_api */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/twt/dispatcher/inc/wlan_twt_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/twt/core/src/wlan_twt_objmgr_handler.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/twt/core/src/wlan_twt_common.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/pmo/dispatcher/inc/wlan_pmo_obj_mgmt_api.h"

struct wlan_lmac_if_rx_ops * __kabi_wrap_qca_cld3_wcn7750_c5_wlan_psoc_get_lmac_if_rxops(struct wlan_objmgr_psoc * __kf_p0) {
    return (wlan_psoc_get_lmac_if_rxops)(__kf_p0);
}

struct wlan_lmac_if_tx_ops * __kabi_wrap_qca_cld3_wcn7750_c5_wlan_psoc_get_lmac_if_txops(struct wlan_objmgr_psoc * __kf_p0) {
    return (wlan_psoc_get_lmac_if_txops)(__kf_p0);
}

/* TU wlan_twt_api | 2 static-inline wrappers | 0 asm helpers | tracepoints=false */
