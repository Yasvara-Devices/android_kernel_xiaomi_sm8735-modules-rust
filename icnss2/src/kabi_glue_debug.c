/* Auto-generated per-TU Layer-2 Kernel ABI C glue: icnss2::debug */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/err.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/seq_file.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/debugfs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/platform/icnss2/main.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/platform/icnss2/debug.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/platform/icnss2/qmi.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/platform/icnss2/power.h"

unsigned long __kabi_wrap_icnss2_copy_from_user(void * __kf_p0, const void * __kf_p1, unsigned long __kf_p2) {
    return (copy_from_user)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_icnss2_kstrtou32(const char * __kf_p0, unsigned int __kf_p1, u32 * __kf_p2) {
    return (kstrtou32)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_icnss2_kstrtou32_from_user(const char * __kf_p0, size_t __kf_p1, unsigned int __kf_p2, u32 * __kf_p3) {
    return (kstrtou32_from_user)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

int __kabi_wrap_icnss2_kstrtou64(const char * __kf_p0, unsigned int __kf_p1, u64 * __kf_p2) {
    return (kstrtou64)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_icnss2_seq_puts(struct seq_file * __kf_p0, const char * __kf_p1) {
    (seq_puts)(__kf_p0, __kf_p1);
}

/* TU debug | 5 static-inline wrappers | 0 asm helpers | tracepoints=false */
