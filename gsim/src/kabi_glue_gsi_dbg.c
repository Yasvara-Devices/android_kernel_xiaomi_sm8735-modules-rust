/* Auto-generated per-TU Layer-2 Kernel ABI C glue: gsim::gsi_dbg */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/completion.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/debugfs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/dma-mapping.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/dataipa/drivers/platform/msm/include/linux/msm_gsi.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/dataipa/drivers/platform/msm/gsi/gsi.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/dataipa/drivers/platform/msm/gsi/gsihal/gsihal.h"

unsigned long __kabi_wrap_gsim_copy_from_user(void * __kf_p0, const void * __kf_p1, unsigned long __kf_p2) {
    return (copy_from_user)(__kf_p0, __kf_p1, __kf_p2);
}

u64 __kabi_wrap_gsim_div_u64(u64 __kf_p0, u32 __kf_p1) {
    return (div_u64)(__kf_p0, __kf_p1);
}

int __kabi_wrap_gsim_kstrtos32(const char * __kf_p0, unsigned int __kf_p1, s32 * __kf_p2) {
    return (kstrtos32)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_gsim_kstrtos32_from_user(const char * __kf_p0, size_t __kf_p1, unsigned int __kf_p2, s32 * __kf_p3) {
    return (kstrtos32_from_user)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

int __kabi_wrap_gsim_kstrtou32(const char * __kf_p0, unsigned int __kf_p1, u32 * __kf_p2) {
    return (kstrtou32)(__kf_p0, __kf_p1, __kf_p2);
}

bool __kabi_wrap_gsim_queue_delayed_work(struct workqueue_struct * __kf_p0, struct delayed_work * __kf_p1, unsigned long __kf_p2) {
    return (queue_delayed_work)(__kf_p0, __kf_p1, __kf_p2);
}

/* TU gsi_dbg | 6 static-inline wrappers | 0 asm helpers | tracepoints=false */
