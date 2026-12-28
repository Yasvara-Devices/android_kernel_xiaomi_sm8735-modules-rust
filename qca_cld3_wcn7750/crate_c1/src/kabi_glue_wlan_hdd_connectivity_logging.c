/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c1::wlan_hdd_connectivity_logging */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_connectivity_logging.h"

qdf_ktime_t __kabi_wrap_qca_cld3_wcn7750_c1_qdf_ktime_get(void) {
    return (qdf_ktime_get)();
}

int64_t __kabi_wrap_qca_cld3_wcn7750_c1_qdf_ktime_to_us(qdf_ktime_t __kf_p0) {
    return (qdf_ktime_to_us)(__kf_p0);
}

enum QDF_OPMODE __kabi_wrap_qca_cld3_wcn7750_c1_wlan_vdev_mlme_get_opmode(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_mlme_get_opmode)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1_wlan_vdev_mlme_is_mlo_link_switch_in_progress(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_mlme_is_mlo_link_switch_in_progress)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c1_wlan_vdev_mlme_is_mlo_link_vdev(struct wlan_objmgr_vdev * __kf_p0) {
    return (wlan_vdev_mlme_is_mlo_link_vdev)(__kf_p0);
}

/* TU wlan_hdd_connectivity_logging | 5 static-inline wrappers | 0 asm helpers | tracepoints=false */
