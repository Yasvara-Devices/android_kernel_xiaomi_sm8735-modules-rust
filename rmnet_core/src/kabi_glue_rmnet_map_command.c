/* Auto-generated per-TU Layer-2 Kernel ABI C glue: rmnet_core::rmnet_map_command */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/netdevice.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/rmnet_config.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/rmnet_map.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/rmnet_private.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/rmnet_vnd.h"

void __kabi_wrap_rmnet_core_list_add_tail_rcu(struct list_head * __kf_p0, struct list_head * __kf_p1) {
    (list_add_tail_rcu)(__kf_p0, __kf_p1);
}

void __kabi_wrap_rmnet_core_list_del_rcu(struct list_head * __kf_p0) {
    (list_del_rcu)(__kf_p0);
}

/* TU rmnet_map_command | 2 static-inline wrappers | 0 asm helpers | tracepoints=false */
