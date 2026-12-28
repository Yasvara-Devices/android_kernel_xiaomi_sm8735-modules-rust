/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c2::target_if_scan */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_mem.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/scan/inc/target_if_scan.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/wmi/inc/wmi_unified_priv.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/scan/dispatcher/inc/wlan_scan_tgt_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/core/inc/target_if.h"

struct wmi_unified * __kabi_wrap_qca_cld3_wcn7750_c2_GET_WMI_HDL_FROM_PDEV(struct wlan_objmgr_pdev * __kf_p0) {
    return (GET_WMI_HDL_FROM_PDEV)(__kf_p0);
}

wmi_unified_t __kabi_wrap_qca_cld3_wcn7750_c2_get_wmi_unified_hdl_from_pdev(struct wlan_objmgr_pdev * __kf_p0) {
    return (get_wmi_unified_hdl_from_pdev)(__kf_p0);
}

wmi_unified_t __kabi_wrap_qca_cld3_wcn7750_c2_get_wmi_unified_hdl_from_psoc(struct wlan_objmgr_psoc * __kf_p0) {
    return (get_wmi_unified_hdl_from_psoc)(__kf_p0);
}

struct wlan_objmgr_psoc * __kabi_wrap_qca_cld3_wcn7750_c2_wlan_pdev_get_psoc(struct wlan_objmgr_pdev * __kf_p0) {
    return (wlan_pdev_get_psoc)(__kf_p0);
}

struct wlan_lmac_if_rx_ops * __kabi_wrap_qca_cld3_wcn7750_c2_wlan_psoc_get_lmac_if_rxops(struct wlan_objmgr_psoc * __kf_p0) {
    return (wlan_psoc_get_lmac_if_rxops)(__kf_p0);
}

struct wlan_scan_obj * __kabi_wrap_qca_cld3_wcn7750_c2_wlan_psoc_get_scan_obj_fl(struct wlan_objmgr_psoc * __kf_p0, const char * __kf_p1, uint32_t __kf_p2) {
    return (wlan_psoc_get_scan_obj_fl)(__kf_p0, __kf_p1, __kf_p2);
}

/* TU target_if_scan | 6 static-inline wrappers | 0 asm helpers | tracepoints=false */
