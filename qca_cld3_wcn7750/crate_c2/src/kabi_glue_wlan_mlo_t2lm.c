/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c2::wlan_mlo_t2lm */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/inc/wlan_objmgr_pdev_obj.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/inc/wlan_objmgr_vdev_obj.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/inc/wlan_objmgr_peer_obj.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlo_mgr/inc/wlan_mlo_mgr_cmn.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/connection_mgr/dispatcher/inc/wlan_cm_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/utils/inc/wlan_utility.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/umac/mlme/mlo_mgr/inc/wlan_t2lm_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/umac/mlme/mlo_mgr/inc/wlan_mlo_link_force.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlo_mgr/inc/wlan_mlo_mgr_sta.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlo_mgr/inc/wlan_mlo_mgr_ap.h"

qdf_time_t __kabi_wrap_qca_cld3_wcn7750_c2_qdf_system_ticks(void) {
    return (qdf_system_ticks)();
}

uint32_t __kabi_wrap_qca_cld3_wcn7750_c2_qdf_system_ticks_to_msecs(unsigned long __kf_p0) {
    return (qdf_system_ticks_to_msecs)(__kf_p0);
}

qdf_ktime_t __kabi_wrap_qca_cld3_wcn7750_c2_qdf_time_ms_to_ktime(uint64_t __kf_p0) {
    return (qdf_time_ms_to_ktime)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_t2lm_dev_lock_acquire(struct wlan_t2lm_context * __kf_p0) {
    (t2lm_dev_lock_acquire)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_t2lm_dev_lock_create(struct wlan_t2lm_context * __kf_p0) {
    (t2lm_dev_lock_create)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_t2lm_dev_lock_destroy(struct wlan_t2lm_context * __kf_p0) {
    (t2lm_dev_lock_destroy)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_t2lm_dev_lock_release(struct wlan_t2lm_context * __kf_p0) {
    (t2lm_dev_lock_release)(__kf_p0);
}

/* TU wlan_mlo_t2lm | 7 static-inline wrappers | 0 asm helpers | tracepoints=false */
