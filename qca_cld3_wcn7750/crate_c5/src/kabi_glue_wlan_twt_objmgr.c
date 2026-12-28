/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c5::wlan_twt_objmgr */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/twt/core/src/wlan_twt_common.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/twt/core/src/wlan_twt_priv.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/twt/core/src/wlan_twt_objmgr_handler.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/inc/wlan_objmgr_peer_obj.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/include/wlan_mlme_cmn.h"

QDF_STATUS __kabi_wrap_qca_cld3_wcn7750_c5_qdf_atomic_init(qdf_atomic_t * __kf_p0) {
    return (qdf_atomic_init)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_twt_lock_create(qdf_mutex_t * __kf_p0) {
    (twt_lock_create)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_twt_lock_destroy(qdf_mutex_t * __kf_p0) {
    (twt_lock_destroy)(__kf_p0);
}

/* TU wlan_twt_objmgr | 3 static-inline wrappers | 0 asm helpers | tracepoints=false */
