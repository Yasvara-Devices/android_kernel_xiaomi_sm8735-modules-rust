/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c5::wlan_twt_common */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/include/wlan_mlme_cmn.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/twt/core/src/wlan_twt_common.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/twt/core/src/wlan_twt_priv.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/obj_mgr/inc/wlan_objmgr_peer_obj.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/twt/dispatcher/inc/wlan_twt_tgt_if_tx_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/umac/twt/core/src/wlan_twt_cfg.h"

void __kabi_wrap_qca_cld3_wcn7750_c5_twt_lock_acquire(qdf_mutex_t * __kf_p0) {
    (twt_lock_acquire)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_twt_lock_release(qdf_mutex_t * __kf_p0) {
    (twt_lock_release)(__kf_p0);
}

/* TU wlan_twt_common | 2 static-inline wrappers | 0 asm helpers | tracepoints=false */
