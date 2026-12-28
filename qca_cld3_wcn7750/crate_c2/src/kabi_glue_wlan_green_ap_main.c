/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c2::wlan_green_ap_main */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/green_ap/core/src/wlan_green_ap_main_i.h"

void __kabi_wrap_qca_cld3_wcn7750_c2_qdf_atomic_add(int __kf_p0, qdf_atomic_t * __kf_p1) {
    (qdf_atomic_add)(__kf_p0, __kf_p1);
}

int32_t __kabi_wrap_qca_cld3_wcn7750_c2_qdf_atomic_read(qdf_atomic_t * __kf_p0) {
    return (qdf_atomic_read)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_qdf_atomic_set(qdf_atomic_t * __kf_p0, int __kf_p1) {
    (qdf_atomic_set)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_qdf_timer_start(qdf_timer_t * __kf_p0, int __kf_p1) {
    (qdf_timer_start)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_obj_lock(struct wlan_objmgr_vdev * __kf_p0) {
    (wlan_vdev_obj_lock)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_wlan_vdev_obj_unlock(struct wlan_objmgr_vdev * __kf_p0) {
    (wlan_vdev_obj_unlock)(__kf_p0);
}

/* TU wlan_green_ap_main | 6 static-inline wrappers | 0 asm helpers | tracepoints=false */
