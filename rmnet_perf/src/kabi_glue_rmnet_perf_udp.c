/* Auto-generated per-TU Layer-2 Kernel ABI C glue: rmnet_perf::rmnet_perf_udp */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/types.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/skbuff.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/hashtable.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/net/ip.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/net/udp.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/rmnet_private.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet-ext/perf/rmnet_perf_udp.h"

bool __kabi_wrap_rmnet_perf_IS_ERR_OR_NULL(const void * __kf_p0) {
    return (IS_ERR_OR_NULL)(__kf_p0);
}

int __kabi_wrap_rmnet_perf_inet6_iif(const struct sk_buff * __kf_p0) {
    return (inet6_iif)(__kf_p0);
}

int __kabi_wrap_rmnet_perf_inet_iif(const struct sk_buff * __kf_p0) {
    return (inet_iif)(__kf_p0);
}

bool __kabi_wrap_rmnet_perf_refcount_inc_not_zero(refcount_t * __kf_p0) {
    return (refcount_inc_not_zero)(__kf_p0);
}

void __kabi_wrap_rmnet_perf_sock_put(struct sock * __kf_p0) {
    (sock_put)(__kf_p0);
}

struct udphdr * __kabi_wrap_rmnet_perf_udp_hdr(const struct sk_buff * __kf_p0) {
    return (udp_hdr)(__kf_p0);
}

/* TU rmnet_perf_udp | 6 static-inline wrappers | 0 asm helpers | tracepoints=false */
