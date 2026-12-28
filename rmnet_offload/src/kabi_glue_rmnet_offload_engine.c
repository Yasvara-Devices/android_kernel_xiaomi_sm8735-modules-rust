/* Auto-generated per-TU Layer-2 Kernel ABI C glue: rmnet_offload::rmnet_offload_engine */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/log2.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/list.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/hashtable.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/rmnet_descriptor.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/rmnet_module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet-ext/offload/rmnet_offload_state.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet-ext/offload/rmnet_offload_tcp.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet-ext/offload/rmnet_offload_udp.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet-ext/offload/rmnet_offload_stats.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet-ext/offload/rmnet_offload_knob.h"

void __kabi_wrap_rmnet_offload_INIT_HLIST_NODE(struct hlist_node * __kf_p0) {
    (INIT_HLIST_NODE)(__kf_p0);
}

void __kabi_wrap_rmnet_offload_INIT_LIST_HEAD(struct list_head * __kf_p0) {
    (INIT_LIST_HEAD)(__kf_p0);
}

int __kabi_wrap_rmnet_offload___ilog2_u32(u32 __kf_p0) {
    return (__ilog2_u32)(__kf_p0);
}

int __kabi_wrap_rmnet_offload___ilog2_u64(u64 __kf_p0) {
    return (__ilog2_u64)(__kf_p0);
}

u32 __kabi_wrap_rmnet_offload_hash_32(u32 __kf_p0, unsigned int __kf_p1) {
    return (hash_32)(__kf_p0, __kf_p1);
}

u32 __kabi_wrap_rmnet_offload_hash_64_generic(u64 __kf_p0, unsigned int __kf_p1) {
    return (hash_64_generic)(__kf_p0, __kf_p1);
}

void __kabi_wrap_rmnet_offload_hash_del(struct hlist_node * __kf_p0) {
    (hash_del)(__kf_p0);
}

void __kabi_wrap_rmnet_offload_hlist_add_head(struct hlist_node * __kf_p0, struct hlist_head * __kf_p1) {
    (hlist_add_head)(__kf_p0, __kf_p1);
}

/* TU rmnet_offload_engine | 8 static-inline wrappers | 0 asm helpers | tracepoints=false */
