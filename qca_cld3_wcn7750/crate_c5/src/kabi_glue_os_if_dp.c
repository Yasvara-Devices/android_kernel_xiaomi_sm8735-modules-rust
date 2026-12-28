/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c5::os_if_dp */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/os_if/dp/inc/os_if_dp.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/utils/nlink/inc/wlan_nlink_srv.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/os_if/linux/wlan_osif_priv.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/dp/dispatcher/inc/wlan_dp_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/os_if/sync/inc/osif_vdev_sync.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/os_if/sync/inc/osif_sync.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/net/netevent.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/os_if/linux/wlan_osif_request_manager.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/dp/ol/inc/ol_defines.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/os_if/dp/inc/os_if_dp_stc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/remoteproc/qcom_rproc.h"

bool __kabi_wrap_qca_cld3_wcn7750_c5_IS_ERR_OR_NULL(const void * __kf_p0) {
    return (IS_ERR_OR_NULL)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c5_cdp_post_data_stall_event(ol_txrx_soc_handle __kf_p0, enum data_stall_log_event_indicator __kf_p1, enum data_stall_log_event_type __kf_p2, uint32_t __kf_p3, uint32_t __kf_p4, enum data_stall_log_recovery_type __kf_p5) {
    (cdp_post_data_stall_event)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5);
}

struct netdev_queue * __kabi_wrap_qca_cld3_wcn7750_c5_netdev_get_tx_queue(const struct net_device * __kf_p0, unsigned int __kf_p1) {
    return (netdev_get_tx_queue)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_qca_cld3_wcn7750_c5_netif_carrier_ok(const struct net_device * __kf_p0) {
    return (netif_carrier_ok)(__kf_p0);
}

bool __kabi_wrap_qca_cld3_wcn7750_c5_netif_tx_queue_stopped(const struct netdev_queue * __kf_p0) {
    return (netif_tx_queue_stopped)(__kf_p0);
}

/* TU os_if_dp | 5 static-inline wrappers | 0 asm helpers | tracepoints=false */
