/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c4::target_if_psoc_timer_tx_ops */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/inc/wlan_objmgr_psoc_obj.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/mlme_objmgr/dispatcher/inc/wlan_mlme_dbg.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/mlme/psoc/inc/target_if_psoc_timer_tx_ops.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/mlme/vdev_mgr/inc/target_if_vdev_mgr_tx_ops.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/target_if/mlme/vdev_mgr/inc/target_if_vdev_mgr_rx_ops.h"

void __kabi_wrap_qca_cld3_wcn7750_c4_qdf_atomic_inc(qdf_atomic_t * __kf_p0) {
    (qdf_atomic_inc)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c4_qdf_atomic_init(qdf_atomic_t * __kf_p0) {
    return (qdf_atomic_init)(__kf_p0);
}

int32_t __kabi_wrap_qca_cld3_wcn7750_c4_qdf_atomic_read(qdf_atomic_t * __kf_p0) {
    return (qdf_atomic_read)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_qdf_atomic_set(qdf_atomic_t * __kf_p0, int __kf_p1) {
    (qdf_atomic_set)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c4_qdf_timer_free(qdf_timer_t * __kf_p0) {
    (qdf_timer_free)(__kf_p0);
}

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c4_qdf_timer_init(qdf_handle_t __kf_p0, qdf_timer_t * __kf_p1, void (*__kf_p2)(void *), void * __kf_p3, QDF_TIMER_TYPE __kf_p4) {
    return (qdf_timer_init)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

bool __kabi_wrap_qca_cld3_wcn7750_c4_qdf_timer_mod(qdf_timer_t * __kf_p0, int __kf_p1) {
    return (qdf_timer_mod)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c4_qdf_timer_sync_cancel(qdf_timer_t * __kf_p0) {
    return (qdf_timer_sync_cancel)(__kf_p0);
}

/* TU target_if_psoc_timer_tx_ops | 8 static-inline wrappers | 0 asm helpers | tracepoints=false */
