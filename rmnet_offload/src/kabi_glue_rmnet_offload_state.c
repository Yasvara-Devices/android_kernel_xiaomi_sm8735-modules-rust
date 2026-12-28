/* Auto-generated per-TU Layer-2 Kernel ABI C glue: rmnet_offload::rmnet_offload_state */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/netdevice.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/rmnet_map.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/rmnet_private.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/qmi_rmnet.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet-ext/offload/rmnet_offload_state.h"

void * __kabi_wrap_rmnet_offload__kzalloc_noprof(size_t __kf_p0, gfp_t __kf_p1, kmalloc_token_t __kf_p2) {
    return (_kzalloc_noprof)(__kf_p0, __kf_p1, __kf_p2);
}

bool __kabi_wrap_rmnet_offload_mem_alloc_profiling_enabled(void) {
    return (mem_alloc_profiling_enabled)();
}

struct net_device * __kabi_wrap_rmnet_offload_netdev_notifier_info_to_dev(const struct netdev_notifier_info * __kf_p0) {
    return (netdev_notifier_info_to_dev)(__kf_p0);
}

void * __kabi_wrap_rmnet_offload_netdev_priv(const struct net_device * __kf_p0) {
    return (netdev_priv)(__kf_p0);
}

/* TU rmnet_offload_state | 4 static-inline wrappers | 0 asm helpers | tracepoints=false */
