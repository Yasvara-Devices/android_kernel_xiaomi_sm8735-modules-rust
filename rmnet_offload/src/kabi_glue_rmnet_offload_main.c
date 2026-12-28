/* Auto-generated per-TU Layer-2 Kernel ABI C glue: rmnet_offload::rmnet_offload_main */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/compiler.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/rcupdate.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/jhash.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/rmnet_descriptor.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/rmnet_handlers.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/rmnet_module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet-ext/offload/rmnet_offload_main.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet-ext/offload/rmnet_offload_state.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet-ext/offload/rmnet_offload_stats.h"

__u16 __kabi_wrap_rmnet_offload___fswab16(__u16 __kf_p0) {
    return (__fswab16)(__kf_p0);
}

__u32 __kabi_wrap_rmnet_offload___fswab32(__u32 __kf_p0) {
    return (__fswab32)(__kf_p0);
}

u32 __kabi_wrap_rmnet_offload_jhash2(const u32 * __kf_p0, u32 __kf_p1, u32 __kf_p2) {
    return (jhash2)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_rmnet_offload_list_add_tail(struct list_head * __kf_p0, struct list_head * __kf_p1) {
    (list_add_tail)(__kf_p0, __kf_p1);
}

void __kabi_wrap_rmnet_offload_list_del_init(struct list_head * __kf_p0) {
    (list_del_init)(__kf_p0);
}

int __kabi_wrap_rmnet_offload_list_is_head(const struct list_head * __kf_p0, const struct list_head * __kf_p1) {
    return (list_is_head)(__kf_p0, __kf_p1);
}

void * __kabi_wrap_rmnet_offload_rmnet_frag_data_ptr(struct rmnet_frag_descriptor * __kf_p0) {
    return (rmnet_frag_data_ptr)(__kf_p0);
}

void __kabi_wrap_rmnet_offload_spin_lock_bh(spinlock_t * __kf_p0) {
    (spin_lock_bh)(__kf_p0);
}

void __kabi_wrap_rmnet_offload_spin_unlock_bh(spinlock_t * __kf_p0) {
    (spin_unlock_bh)(__kf_p0);
}

/* TU rmnet_offload_main | 9 static-inline wrappers | 0 asm helpers | tracepoints=false */
