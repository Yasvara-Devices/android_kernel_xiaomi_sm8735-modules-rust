/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c2::wlan_pmo_static_config */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/pmo/core/inc/wlan_pmo_static_config.h"

uint8_t __kabi_wrap_qca_cld3_wcn7750_c2_pmo_get_and_increment_wow_default_ptrn(struct pmo_vdev_priv_obj * __kf_p0) {
    return (pmo_get_and_increment_wow_default_ptrn)(__kf_p0);
}

struct wlan_objmgr_psoc * __kabi_wrap_qca_cld3_wcn7750_c2_pmo_vdev_get_psoc(struct wlan_objmgr_vdev * __kf_p0) {
    return (pmo_vdev_get_psoc)(__kf_p0);
}

struct pmo_psoc_priv_obj * __kabi_wrap_qca_cld3_wcn7750_c2_pmo_vdev_get_psoc_priv(struct wlan_objmgr_vdev * __kf_p0) {
    return (pmo_vdev_get_psoc_priv)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_qdf_spin_lock(qdf_spinlock_t * __kf_p0, const char * __kf_p1) {
    (qdf_spin_lock)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c2_qdf_spin_unlock(qdf_spinlock_t * __kf_p0) {
    (qdf_spin_unlock)(__kf_p0);
}

/* TU wlan_pmo_static_config | 5 static-inline wrappers | 0 asm helpers | tracepoints=false */
