/* Auto-generated per-TU Layer-2 Kernel ABI C glue: rmnet_perf::rmnet_perf_main */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/skbuff.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/in.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/udp.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/ip.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/ipv6.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/net/ip.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/rmnet_module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet-ext/perf/rmnet_perf_tcp.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet-ext/perf/rmnet_perf_udp.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/rmnet_qmap.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/net/genetlink.h"

__u16 __kabi_wrap_rmnet_perf___fswab16(__u16 __kf_p0) {
    return (__fswab16)(__kf_p0);
}

void * __kabi_wrap_rmnet_perf__kzalloc_noprof(size_t __kf_p0, gfp_t __kf_p1, kmalloc_token_t __kf_p2) {
    return (_kzalloc_noprof)(__kf_p0, __kf_p1, __kf_p2);
}

struct sk_buff * __kabi_wrap_rmnet_perf_alloc_skb(unsigned int __kf_p0, gfp_t __kf_p1) {
    return (alloc_skb)(__kf_p0, __kf_p1);
}

void __kabi_wrap_rmnet_perf_dev_put(struct net_device * __kf_p0) {
    (dev_put)(__kf_p0);
}

void __kabi_wrap_rmnet_perf_genlmsg_end(struct sk_buff * __kf_p0, void * __kf_p1) {
    (genlmsg_end)(__kf_p0, __kf_p1);
}

int __kabi_wrap_rmnet_perf_genlmsg_multicast(const struct genl_family * __kf_p0, struct sk_buff * __kf_p1, u32 __kf_p2, unsigned int __kf_p3, gfp_t __kf_p4) {
    return (genlmsg_multicast)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

struct sk_buff * __kabi_wrap_rmnet_perf_genlmsg_new(size_t __kf_p0, gfp_t __kf_p1) {
    return (genlmsg_new)(__kf_p0, __kf_p1);
}

int __kabi_wrap_rmnet_perf_genlmsg_reply(struct sk_buff * __kf_p0, struct genl_info * __kf_p1) {
    return (genlmsg_reply)(__kf_p0, __kf_p1);
}

struct iphdr * __kabi_wrap_rmnet_perf_ip_hdr(const struct sk_buff * __kf_p0) {
    return (ip_hdr)(__kf_p0);
}

bool __kabi_wrap_rmnet_perf_ip_is_fragment(const struct iphdr * __kf_p0) {
    return (ip_is_fragment)(__kf_p0);
}

struct ipv6hdr * __kabi_wrap_rmnet_perf_ipv6_hdr(const struct sk_buff * __kf_p0) {
    return (ipv6_hdr)(__kf_p0);
}

bool __kabi_wrap_rmnet_perf_mem_alloc_profiling_enabled(void) {
    return (mem_alloc_profiling_enabled)();
}

void __kabi_wrap_rmnet_perf_nlmsg_free(struct sk_buff * __kf_p0) {
    (nlmsg_free)(__kf_p0);
}

void __kabi_wrap_rmnet_perf_rmnet_module_hook_unregister(const struct rmnet_module_hook_register_info * __kf_p0, int __kf_p1) {
    (rmnet_module_hook_unregister)(__kf_p0, __kf_p1);
}

void * __kabi_wrap_rmnet_perf_skb_header_pointer(const struct sk_buff * __kf_p0, int __kf_p1, int __kf_p2, void * __kf_p3) {
    return (skb_header_pointer)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

int __kabi_wrap_rmnet_perf_skb_linearize(struct sk_buff * __kf_p0) {
    return (skb_linearize)(__kf_p0);
}

/* TU rmnet_perf_main | 16 static-inline wrappers | 0 asm helpers | tracepoints=false */
