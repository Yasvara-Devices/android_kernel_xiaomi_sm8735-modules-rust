/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c2::wlan_mlo_mgr_aid */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlo_mgr/inc/wlan_mlo_mgr_main.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlo_mgr/inc/wlan_mlo_mgr_ap.h"

void __kabi_wrap_qca_cld3_wcn7750_c2_ml_aid_lock_acquire(struct mlo_mgr_context * __kf_p0) {
    (ml_aid_lock_acquire)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_ml_aid_lock_release(struct mlo_mgr_context * __kf_p0) {
    (ml_aid_lock_release)(__kf_p0);
}

struct wlan_vdev_aid_mgr * __kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_mlme_get_aid_mgr(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_mlme_get_aid_mgr)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_mlme_set_aid_mgr(struct wlan_objmgr_vdev * __kf_p0, struct wlan_vdev_aid_mgr * __kf_p1) {
    (wlan_vdev_mlme_set_aid_mgr)(__kf_p0, __kf_p1);
}

/* TU wlan_mlo_mgr_aid | 4 static-inline wrappers | 0 asm helpers | tracepoints=false */
