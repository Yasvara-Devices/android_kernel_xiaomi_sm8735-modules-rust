/* Auto-generated per-TU Layer-2 Kernel ABI C glue: qca_cld3_wcn7750_c0::wlan_hdd_tx_rx */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/os_if/sync/inc/osif_sync.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_tx_rx.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_softap_tx_rx.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_napi.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/inetdevice.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/cds/inc/cds_utils.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/dp/inc/cdp_txrx_flow_ctrl_v2.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_power.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/hif/inc/target_type.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_object_manager.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_sar_limits.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/components/dp/dispatcher/inc/wlan_dp_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/os_if/dp/inc/os_if_dp.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/ipa/dispatcher/inc/wlan_ipa_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_stats.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/psoc_mgr/dispatcher/inc/wlan_psoc_mlme_ucfg_api.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/qcacld-3.0/core/hdd/inc/wlan_hdd_wondertap.h"

bool __kabi_wrap_qca_cld3_wcn7750_c0___netif_tx_trylock(struct netdev_queue * __kf_p0) {
    return (__netif_tx_trylock)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0___netif_tx_unlock(struct netdev_queue * __kf_p0) {
    (__netif_tx_unlock)(__kf_p0);
}

s64 __kabi_wrap_qca_cld3_wcn7750_c0_ktime_to_us(const ktime_t __kf_p0) {
    return (ktime_to_us)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_netif_stop_subqueue(struct net_device * __kf_p0, u16 __kf_p1) {
    (netif_stop_subqueue)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_netif_tx_start_all_queues(struct net_device * __kf_p0) {
    (netif_tx_start_all_queues)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_netif_tx_wake_all_queues(struct net_device * __kf_p0) {
    (netif_tx_wake_all_queues)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_netif_wake_subqueue(struct net_device * __kf_p0, u16 __kf_p1) {
    (netif_wake_subqueue)(__kf_p0, __kf_p1);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_spin_lock_bh(spinlock_t * __kf_p0) {
    (spin_lock_bh)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_spin_unlock_bh(spinlock_t * __kf_p0) {
    (spin_unlock_bh)(__kf_p0);
}

void __kabi_wrap_qca_cld3_wcn7750_c0_txq_trans_update(const struct net_device * __kf_p0, struct netdev_queue * __kf_p1) {
    (txq_trans_update)(__kf_p0, __kf_p1);
}

/* TU wlan_hdd_tx_rx | 10 static-inline wrappers | 0 asm helpers | tracepoints=false */
