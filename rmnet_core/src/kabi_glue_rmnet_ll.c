/* Auto-generated per-TU Layer-2 Kernel ABI C glue: rmnet_core::rmnet_ll */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/netdevice.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/out/target/product/onyx/obj/KERNEL_OBJ/include/generated/uapi/linux/version.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/rmnet_ll.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/rmnet_ll_core.h"

struct page * __kabi_wrap_rmnet_core___dev_alloc_pages_noprof(gfp_t __kf_p0, unsigned int __kf_p1) {
    return (__dev_alloc_pages_noprof)(__kf_p0, __kf_p1);
}

void __kabi_wrap_rmnet_core_list_move_tail(struct list_head * __kf_p0, struct list_head * __kf_p1) {
    (list_move_tail)(__kf_p0, __kf_p1);
}

void __kabi_wrap_rmnet_core_list_splice_tail_init(struct list_head * __kf_p0, struct list_head * __kf_p1) {
    (list_splice_tail_init)(__kf_p0, __kf_p1);
}

/* TU rmnet_ll | 3 static-inline wrappers | 0 asm helpers | tracepoints=false */
