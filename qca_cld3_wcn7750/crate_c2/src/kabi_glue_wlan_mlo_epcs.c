/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c2::wlan_mlo_epcs */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/inc/wlan_objmgr_pdev_obj.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/inc/wlan_objmgr_vdev_obj.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/inc/wlan_objmgr_peer_obj.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlo_mgr/inc/wlan_mlo_mgr_cmn.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/connection_mgr/dispatcher/inc/wlan_cm_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlo_mgr/inc/utils_mlo.h"

void __kabi_wrap_qca_cld3_wcn7750_c2_epcs_dev_lock_acquire(struct wlan_epcs_context * __kf_p0) {
    (epcs_dev_lock_acquire)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_epcs_dev_lock_release(struct wlan_epcs_context * __kf_p0) {
    (epcs_dev_lock_release)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_epcs_dev_peer_lock_acquire(struct wlan_mlo_peer_epcs_info * __kf_p0) {
    (epcs_dev_peer_lock_acquire)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_epcs_dev_peer_lock_release(struct wlan_mlo_peer_epcs_info * __kf_p0) {
    (epcs_dev_peer_lock_release)(__kf_p0);
}

/* TU wlan_mlo_epcs | 4 static-inline wrappers | 0 asm helpers | tracepoints=false */
