/* Auto-generated per-TU Layer-2 Kernel ABI C glue: rmnet_shs::rmnet_shs_config */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/kernel.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/netdevice.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/rmnet_map.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/rmnet_private.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet-ext/shs/rmnet_shs_config.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet-ext/shs/rmnet_shs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet-ext/shs/rmnet_shs_ll.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet-ext/shs/rmnet_shs_wq_genl.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet-ext/shs/rmnet_shs_common.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet-ext/shs/rmnet_shs_modules.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/rmnet_module.h"

int __kabi_wrap_rmnet_shs_DATARMNET7fcf8c178f(void) {
    return (DATARMNET7fcf8c178f)();
}

int __kabi_wrap_rmnet_shs_DATARMNETed3cac41ac(void) {
    return (DATARMNETed3cac41ac)();
}

struct net_device * __kabi_wrap_rmnet_shs_netdev_notifier_info_to_dev(const struct netdev_notifier_info * __kf_p0) {
    return (netdev_notifier_info_to_dev)(__kf_p0);
}

void * __kabi_wrap_rmnet_shs_netdev_priv(const struct net_device * __kf_p0) {
    return (netdev_priv)(__kf_p0);
}

void __kabi_wrap_rmnet_shs_t0_trace_rmnet_shs_high(u8 __kf_p0, u8 __kf_p1, u32 __kf_p2, u32 __kf_p3, u64 __kf_p4, u64 __kf_p5, void * __kf_p6, void * __kf_p7) {
    (trace_rmnet_shs_high)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5, __kf_p6, __kf_p7);
}

/* TU rmnet_shs_config | 5 static-inline wrappers | 0 asm helpers | tracepoints=false */
