/* Auto-generated per-TU Layer-2 Kernel ABI C glue: nt36532_touch::nt36xxx_ext_proc */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/proc_fs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/seq_file.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/touch-drivers/nt36532/nt36xxx.h"

int __kabi_wrap_nt36532_touch_kstrtou32(const char * __kf_p0, unsigned int __kf_p1, u32 * __kf_p2) {
    return (kstrtou32)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_nt36532_touch_seq_puts(struct seq_file * __kf_p0, const char * __kf_p1) {
    (seq_puts)(__kf_p0, __kf_p1);
}

/* TU nt36xxx_ext_proc | 2 static-inline wrappers | 0 asm helpers | tracepoints=false */
