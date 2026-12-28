/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c1::wlan_scan_ucfg_api */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/scheduler/inc/scheduler_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/scan/dispatcher/inc/wlan_scan_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/serialization/inc/wlan_serialization_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/scan/dispatcher/inc/wlan_scan_tgt_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/scan/dispatcher/inc/wlan_scan_utils_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/regulatory/dispatcher/inc/wlan_reg_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/utils/inc/wlan_utility.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/scan/core/src/wlan_scan_manager.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/pmo/dispatcher/inc/wlan_pmo_obj_mgmt_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/dfs/dispatcher/inc/wlan_dfs_utils_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/cmn_services/policy_mgr/inc/wlan_policy_mgr_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/cfg/inc/cfg_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/scan/dispatcher/inc/wlan_extscan_api.h"

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c1_wlan_extscan_global_deinit(void) {
    return (wlan_extscan_global_deinit)();
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c1_wlan_extscan_global_init(struct wlan_objmgr_psoc * __kf_p0, struct wlan_scan_obj * __kf_p1) {
    return (wlan_extscan_global_init)(__kf_p0, __kf_p1);
}

struct wlan_scan_obj * __kabi_wrap_qca_cld3_wcn7750_c1_wlan_pdev_get_scan_obj(struct wlan_objmgr_pdev * __kf_p0) {
    return (wlan_pdev_get_scan_obj)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1_wlan_reg_is_49ghz_freq(qdf_freq_t __kf_p0) {
    return (wlan_reg_is_49ghz_freq)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c1_wlan_scan_psoc_set_enable(struct wlan_objmgr_psoc * __kf_p0, enum scan_disable_reason __kf_p1) {
    return (wlan_scan_psoc_set_enable)(__kf_p0, __kf_p1);
}

struct scan_default_params * __kabi_wrap_qca_cld3_wcn7750_c1_wlan_vdev_get_def_scan_params(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_get_def_scan_params)(__kf_p0);
}

/* TU wlan_scan_ucfg_api | 6 static-inline wrappers | 0 asm helpers | tracepoints=false */
