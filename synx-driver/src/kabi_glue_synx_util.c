/* Auto-generated per-TU Layer-2 Kernel ABI C glue: synx_driver::synx_util */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/slab.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/vmalloc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/synx-kernel/msm/synx/synx_debugfs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/synx-kernel/msm/synx/synx_util.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/synx-kernel/msm/synx/synx_interop.h"

void __kabi_wrap_synx_driver_clear_bit(long __kf_p0, volatile unsigned long * __kf_p1) {
    (clear_bit)(__kf_p0, __kf_p1);
}

void __kabi_wrap_synx_driver_hash_del(struct hlist_node * __kf_p0) {
    (hash_del)(__kf_p0);
}

int __kabi_wrap_synx_driver_kref_put(struct kref * __kf_p0, void (*__kf_p1)(struct kref *)) {
    return (kref_put)(__kf_p0, __kf_p1);
}

unsigned int __kabi_wrap_synx_driver_kref_read(const struct kref * __kf_p0) {
    return (kref_read)(__kf_p0);
}

void __kabi_wrap_synx_driver_list_add_tail(struct list_head * __kf_p0, struct list_head * __kf_p1) {
    (list_add_tail)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_synx_driver_test_and_set_bit(long __kf_p0, volatile unsigned long * __kf_p1) {
    return (test_and_set_bit)(__kf_p0, __kf_p1);
}

void __kabi_asm_synx_driver_synx_util_3(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"msm/synx/synx_util.c\"; .popsection; .long 14472b - .; .short 105; .short 0; .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

/* TU synx_util | 6 static-inline wrappers | 1 asm helpers | tracepoints=false */
