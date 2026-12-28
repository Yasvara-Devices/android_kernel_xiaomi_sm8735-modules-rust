/* Auto-generated per-TU Layer-2 Kernel ABI C glue: rmnet_wlan::rmnet_wlan_connection */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/types.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/skbuff.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/netdevice.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/net/ip.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/net/netfilter/nf_conntrack.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/rmnet_module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet-ext/wlan/rmnet_wlan.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet-ext/wlan/rmnet_wlan_connection.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet-ext/wlan/rmnet_wlan_stats.h"

struct neighbour * __kabi_wrap_rmnet_wlan_dst_neigh_lookup(const struct dst_entry * __kf_p0, const void * __kf_p1) {
    return (dst_neigh_lookup)(__kf_p0, __kf_p1);
}

int __kabi_wrap_rmnet_wlan_dst_output(struct net * __kf_p0, struct sock * __kf_p1, struct sk_buff * __kf_p2) {
    return (dst_output)(__kf_p0, __kf_p1, __kf_p2);
}

struct flowi * __kabi_wrap_rmnet_wlan_flowi4_to_flowi(struct flowi4 * __kf_p0) {
    return (flowi4_to_flowi)(__kf_p0);
}

struct flowi * __kabi_wrap_rmnet_wlan_flowi6_to_flowi(struct flowi6 * __kf_p0) {
    return (flowi6_to_flowi)(__kf_p0);
}

struct rtable * __kabi_wrap_rmnet_wlan_ip_route_output_key(struct net * __kf_p0, struct flowi4 * __kf_p1) {
    return (ip_route_output_key)(__kf_p0, __kf_p1);
}

void __kabi_wrap_rmnet_wlan_ip_rt_put(struct rtable * __kf_p0) {
    (ip_rt_put)(__kf_p0);
}

void __kabi_wrap_rmnet_wlan_neigh_release(struct neighbour * __kf_p0) {
    (neigh_release)(__kf_p0);
}

void __kabi_wrap_rmnet_wlan_nf_ct_set(struct sk_buff * __kf_p0, struct nf_conn * __kf_p1, enum ip_conntrack_info __kf_p2) {
    (nf_ct_set)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_rmnet_wlan_rcu_read_lock_held(void) {
    return (rcu_read_lock_held)();
}

void __kabi_wrap_rmnet_wlan_rmnet_module_hook_unregister(const struct rmnet_module_hook_register_info * __kf_p0, int __kf_p1) {
    (rmnet_module_hook_unregister)(__kf_p0, __kf_p1);
}

void __kabi_wrap_rmnet_wlan_skb_dst_set(struct sk_buff * __kf_p0, struct dst_entry * __kf_p1) {
    (skb_dst_set)(__kf_p0, __kf_p1);
}

unsigned int __kabi_wrap_rmnet_wlan_skb_headlen(const struct sk_buff * __kf_p0) {
    return (skb_headlen)(__kf_p0);
}

bool __kabi_wrap_rmnet_wlan_skb_is_nonlinear(const struct sk_buff * __kf_p0) {
    return (skb_is_nonlinear)(__kf_p0);
}

void __kabi_wrap_rmnet_wlan_skb_reset_network_header(struct sk_buff * __kf_p0) {
    (skb_reset_network_header)(__kf_p0);
}

struct udphdr * __kabi_wrap_rmnet_wlan_udp_hdr(const struct sk_buff * __kf_p0) {
    return (udp_hdr)(__kf_p0);
}

/* TU rmnet_wlan_connection | 15 static-inline wrappers | 0 asm helpers | tracepoints=false */
