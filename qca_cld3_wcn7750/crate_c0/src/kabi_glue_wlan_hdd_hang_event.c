/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c0::wlan_hdd_hang_event */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_hang_event_notifier.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_hang_event.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_object_manager.h"

enum wlan_vdev_state __kabi_wrap_qca_cld3_wcn7750_c0_wlan_vdev_mlme_get_state(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_mlme_get_state)(__kf_p0);
}

enum wlan_vdev_state __kabi_wrap_qca_cld3_wcn7750_c0_wlan_vdev_mlme_get_substate(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_mlme_get_substate)(__kf_p0);
}

/* TU wlan_hdd_hang_event | 2 static-inline wrappers | 0 asm helpers | tracepoints=false */
