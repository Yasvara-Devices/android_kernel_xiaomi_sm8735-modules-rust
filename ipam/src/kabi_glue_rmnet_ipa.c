/* Auto-generated per-TU Layer-2 Kernel ABI C glue: ipam::rmnet_ipa */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/completion.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/if_arp.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/of_device.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/out/target/product/onyx/obj/KERNEL_OBJ/include/generated/uapi/linux/version.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/debugfs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/net/pkt_sched.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/remoteproc/qcom_rproc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/dataipa/drivers/platform/msm/ipa/ipa_v3/ipa_qmi_service.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/dataipa/drivers/platform/msm/ipa/ipa_v3/ipa_elf_dump.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/net/ipv6.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/if_rmnet.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/dataipa/drivers/platform/msm/ipa/ipa_v3/ipa_mhi_proxy.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/dataipa/drivers/platform/msm/ipa/ipa_v3/ipa_trace.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/dataipa/drivers/platform/msm/ipa/ipa_v3/ipa_odl.h"

void __kabi_wrap_ipam___netif_tx_lock_bh(struct netdev_queue * __kf_p0) {
    (__netif_tx_lock_bh)(__kf_p0);
}

void __kabi_wrap_ipam___netif_tx_unlock_bh(struct netdev_queue * __kf_p0) {
    (__netif_tx_unlock_bh)(__kf_p0);
}

struct net * __kabi_wrap_ipam_dev_net(const struct net_device * __kf_p0) {
    return (dev_net)(__kf_p0);
}

void __kabi_wrap_ipam_imp_handle_modem_ready(void) {
    (imp_handle_modem_ready)();
}

void __kabi_wrap_ipam_imp_handle_modem_shutdown(void) {
    (imp_handle_modem_shutdown)();
}

struct netdev_queue * __kabi_wrap_ipam_netdev_get_tx_queue(const struct net_device * __kf_p0, unsigned int __kf_p1) {
    return (netdev_get_tx_queue)(__kf_p0, __kf_p1);
}

void * __kabi_wrap_ipam_netdev_priv(const struct net_device * __kf_p0) {
    return (netdev_priv)(__kf_p0);
}

bool __kabi_wrap_ipam_netif_queue_stopped(const struct net_device * __kf_p0) {
    return (netif_queue_stopped)(__kf_p0);
}

void __kabi_wrap_ipam_netif_start_queue(struct net_device * __kf_p0) {
    (netif_start_queue)(__kf_p0);
}

void __kabi_wrap_ipam_netif_stop_queue(struct net_device * __kf_p0) {
    (netif_stop_queue)(__kf_p0);
}

void __kabi_wrap_ipam_netif_trans_update(struct net_device * __kf_p0) {
    (netif_trans_update)(__kf_p0);
}

void __kabi_wrap_ipam_netif_wake_queue(struct net_device * __kf_p0) {
    (netif_wake_queue)(__kf_p0);
}

bool __kabi_wrap_ipam_schedule_work(struct work_struct * __kf_p0) {
    return (schedule_work)(__kf_p0);
}

void __kabi_wrap_ipam_skb_record_rx_queue(struct sk_buff * __kf_p0, u16 __kf_p1) {
    (skb_record_rx_queue)(__kf_p0, __kf_p1);
}

void __kabi_wrap_ipam_skb_set_mac_header(struct sk_buff * __kf_p0, const int __kf_p1) {
    (skb_set_mac_header)(__kf_p0, __kf_p1);
}

void __kabi_wrap_ipam_t39_init_completion(struct completion * __kf_p0) {
    (init_completion)(__kf_p0);
}

void __kabi_wrap_ipam_t39_trace_rmnet_ipa_netif_rcv_skb3(const struct sk_buff * __kf_p0, unsigned long __kf_p1) {
    (trace_rmnet_ipa_netif_rcv_skb3)(__kf_p0, __kf_p1);
}

void __kabi_wrap_ipam_t39_trace_rmnet_ipa_netifrx3(unsigned long __kf_p0) {
    (trace_rmnet_ipa_netifrx3)(__kf_p0);
}

/* TU rmnet_ipa | 18 static-inline wrappers | 0 asm helpers | tracepoints=false */
