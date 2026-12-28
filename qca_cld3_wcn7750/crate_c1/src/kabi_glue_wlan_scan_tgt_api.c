/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c1::wlan_scan_tgt_api */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/inc/wlan_cmn.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_list.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/scan/core/src/wlan_scan_main.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/scan/dispatcher/inc/wlan_scan_utils_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/scan/dispatcher/inc/wlan_scan_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/scan/dispatcher/inc/wlan_scan_tgt_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/scan/core/src/wlan_scan_manager.h"

struct pdev_scan_ev_handler * __kabi_wrap_qca_cld3_wcn7750_c1_wlan_pdev_get_pdev_scan_ev_handlers(struct wlan_objmgr_pdev * __kf_p0) {
    return (wlan_pdev_get_pdev_scan_ev_handlers)(__kf_p0);
}

struct wlan_lmac_if_rx_ops * __kabi_wrap_qca_cld3_wcn7750_c1_wlan_psoc_get_lmac_if_rxops(struct wlan_objmgr_psoc * __kf_p0) {
    return (wlan_psoc_get_lmac_if_rxops)(__kf_p0);
}

/* TU wlan_scan_tgt_api | 2 static-inline wrappers | 0 asm helpers | tracepoints=false */
