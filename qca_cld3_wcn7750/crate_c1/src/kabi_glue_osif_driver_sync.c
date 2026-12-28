/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c1::osif_driver_sync */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/os_if/sync/src/__osif_driver_sync.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/os_if/sync/inc/osif_driver_sync.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/qdf/inc/qdf_lock.h"

void __kabi_wrap_qca_cld3_wcn7750_c1_qdf_spinlock_create(qdf_spinlock_t * __kf_p0, const char * __kf_p1, int __kf_p2) {
    (qdf_spinlock_create)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_qca_cld3_wcn7750_c1_qdf_spinlock_destroy(qdf_spinlock_t * __kf_p0) {
    (qdf_spinlock_destroy)(__kf_p0);
}

/* TU osif_driver_sync | 2 static-inline wrappers | 0 asm helpers | tracepoints=false */
