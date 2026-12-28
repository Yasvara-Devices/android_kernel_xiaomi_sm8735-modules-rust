/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c3::wlan_policy_mgr_core */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/cmn_services/policy_mgr/src/wlan_policy_mgr_i.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/mlme/dispatcher/inc/wlan_mlme_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/umac/mlme/connection_mgr/dispatcher/inc/wlan_cm_roam_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/mlme/dispatcher/inc/wlan_mlme_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/connection_mgr/dispatcher/inc/wlan_cm_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/connection_mgr/dispatcher/inc/wlan_cm_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/core/inc/target_if.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/nan/core/inc/wlan_nan_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/nan/dispatcher/inc/wlan_nan_api_i.h"

const char * __kabi_wrap_qca_cld3_wcn7750_c3_device_mode_to_string(uint32_t __kf_p0) {
    return (device_mode_to_string)(__kf_p0);
}

const char * __kabi_wrap_qca_cld3_wcn7750_c3_pcl_type_to_string(uint32_t __kf_p0) {
    return (pcl_type_to_string)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c3_policy_mgr_is_3vifs_mcc_to_scc_enabled(struct wlan_objmgr_psoc * __kf_p0) {
    return (policy_mgr_is_3vifs_mcc_to_scc_enabled)(__kf_p0);
}

int32_t __kabi_wrap_qca_cld3_wcn7750_c3_target_if_get_conc_scan_config_bits(struct target_psoc_info * __kf_p0) {
    return (target_if_get_conc_scan_config_bits)(__kf_p0);
}

/* TU wlan_policy_mgr_core | 4 static-inline wrappers | 0 asm helpers | tracepoints=false */
