/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c5::target_if_coex */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/coex/core/inc/wlan_coex_main.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/target_if/coex/inc/target_if_coex.h"

struct wmi_unified * __kabi_wrap_qca_cld3_wcn7750_c5_GET_WMI_HDL_FROM_PDEV(struct wlan_objmgr_pdev * __kf_p0) {
    return (GET_WMI_HDL_FROM_PDEV)(__kf_p0);
}

struct coex_psoc_obj * __kabi_wrap_qca_cld3_wcn7750_c5_wlan_psoc_get_coex_obj_fl(struct wlan_objmgr_psoc * __kf_p0, const char * __kf_p1, uint32_t __kf_p2) {
    return (wlan_psoc_get_coex_obj_fl)(__kf_p0, __kf_p1, __kf_p2);
}

struct wlan_lmac_if_dbam_rx_ops * __kabi_wrap_qca_cld3_wcn7750_c5_wlan_psoc_get_dbam_rx_ops(struct wlan_objmgr_psoc * __kf_p0) {
    return (wlan_psoc_get_dbam_rx_ops)(__kf_p0);
}

/* TU target_if_coex | 3 static-inline wrappers | 0 asm helpers | tracepoints=false */
