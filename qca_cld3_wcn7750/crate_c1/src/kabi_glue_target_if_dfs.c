/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c1::target_if_dfs */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/core/inc/target_if.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/dfs/inc/target_if_dfs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/fw-api/fw/wlan_module_ids.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/scan/dispatcher/inc/wlan_scan_tgt_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/wmi/inc/wmi_unified_dfs_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/init_deinit/inc/init_deinit_lmac.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/regulatory/dispatcher/inc/wlan_reg_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/dfs/inc/target_if_dfs_full_offload.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/dfs/inc/target_if_dfs_partial_offload.h"

struct wmi_unified * __kabi_wrap_qca_cld3_wcn7750_c1_GET_WMI_HDL_FROM_PDEV(struct wlan_objmgr_pdev * __kf_p0) {
    return (GET_WMI_HDL_FROM_PDEV)(__kf_p0);
}

wmi_unified_t __kabi_wrap_qca_cld3_wcn7750_c1_get_wmi_unified_hdl_from_psoc(struct wlan_objmgr_psoc * __kf_p0) {
    return (get_wmi_unified_hdl_from_psoc)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c1_target_if_dfs_get_caps(struct wlan_objmgr_pdev * __kf_p0, struct wlan_dfs_caps * __kf_p1) {
    return (target_if_dfs_get_caps)(__kf_p0, __kf_p1);
}

struct wlan_lmac_if_dfs_rx_ops * __kabi_wrap_qca_cld3_wcn7750_c1_target_if_dfs_get_rx_ops(struct wlan_objmgr_psoc * __kf_p0) {
    return (target_if_dfs_get_rx_ops)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c1_target_if_dfs_reg_phyerr_events(struct wlan_objmgr_psoc * __kf_p0) {
    return (target_if_dfs_reg_phyerr_events)(__kf_p0);
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c1_target_psoc_get_target_type(struct target_psoc_info * __kf_p0) {
    return (target_psoc_get_target_type)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c1_target_send_agile_ch_cfg_cmd(struct wlan_objmgr_pdev * __kf_p0, struct dfs_agile_cac_params * __kf_p1) {
    return (target_send_agile_ch_cfg_cmd)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c1_target_send_ocac_abort_cmd(struct wlan_objmgr_pdev * __kf_p0) {
    return (target_send_ocac_abort_cmd)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c1_target_send_subchan_marking_pdev_param(struct wlan_objmgr_pdev * __kf_p0, bool __kf_p1) {
    return (target_send_subchan_marking_pdev_param)(__kf_p0, __kf_p1);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c1_target_send_usenol_pdev_param(struct wlan_objmgr_pdev * __kf_p0, bool __kf_p1) {
    return (target_send_usenol_pdev_param)(__kf_p0, __kf_p1);
}

/* TU target_if_dfs | 10 static-inline wrappers | 0 asm helpers | tracepoints=false */
