/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c1::wlan_hdd_peer_txq_flush */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/os_if/sync/inc/osif_sync.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_includes.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_peer_txq_flush.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_object_manager.h"

int __kabi_wrap_qca_cld3_wcn7750_c1_cdp_set_peer_txq_flush_config(ol_txrx_soc_handle __kf_p0, uint8_t __kf_p1, uint8_t * __kf_p2, uint8_t __kf_p3, uint32_t __kf_p4, enum cdp_peer_txq_flush_policy __kf_p5) {
    return (cdp_set_peer_txq_flush_config)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5);
}

/* TU wlan_hdd_peer_txq_flush | 1 static-inline wrappers | 0 asm helpers | tracepoints=false */
