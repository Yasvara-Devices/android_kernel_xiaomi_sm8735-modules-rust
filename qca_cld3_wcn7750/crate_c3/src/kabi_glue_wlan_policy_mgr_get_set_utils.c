/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c3::wlan_policy_mgr_get_set_utils */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/core/inc/target_if.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/cmn_services/policy_mgr/src/wlan_policy_mgr_i.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/nan/core/inc/wlan_nan_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/mlme/dispatcher/inc/wlan_mlme_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/mlme/core/inc/wlan_mlme_vdev_mgr_interface.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlo_mgr/inc/wlan_mlo_mgr_sta.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/umac/mlme/connection_mgr/dispatcher/inc/wlan_cm_roam_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/mlme/dispatcher/inc/wlan_mlme_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/p2p/dispatcher/inc/wlan_p2p_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/umac/mlme/mlo_mgr/inc/wlan_mlo_link_force.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/cmn_services/policy_mgr/inc/wlan_policy_mgr_ll_sap.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/nan/dispatcher/inc/wlan_nan_api_i.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/cfg/inc/cfg_ucfg_api.h"

bool __kabi_wrap_qca_cld3_wcn7750_c3___qdf_test_and_clear_bit(unsigned int __kf_p0, unsigned long * __kf_p1) {
    return (__qdf_test_and_clear_bit)(__kf_p0, __kf_p1);
}

const char * __kabi_wrap_qca_cld3_wcn7750_c3_force_mode_to_string(uint32_t __kf_p0) {
    return (force_mode_to_string)(__kf_p0);
}

int __kabi_wrap_qca_cld3_wcn7750_c3_qdf_atomic_test_and_set_bit(int __kf_p0, volatile unsigned long * __kf_p1) {
    return (qdf_atomic_test_and_set_bit)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c3_wlan_reg_is_afc_power_event_received(struct wlan_objmgr_pdev * __kf_p0) {
    return (wlan_reg_is_afc_power_event_received)(__kf_p0);
}

uint16_t __kabi_wrap_qca_cld3_wcn7750_c3_wlan_vdev_get_peer_count(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_get_peer_count)(__kf_p0);
}

/* TU wlan_policy_mgr_get_set_utils | 5 static-inline wrappers | 0 asm helpers | tracepoints=false */
