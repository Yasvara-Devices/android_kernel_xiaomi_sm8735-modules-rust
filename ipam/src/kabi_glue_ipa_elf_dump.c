/* Auto-generated per-TU Layer-2 Kernel ABI C glue: ipam::ipa_elf_dump */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/elf.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/ipc_logging.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/soc/qcom/smem.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/soc/qcom/qcom_ramdump.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/dataipa/drivers/platform/msm/ipa/ipa_v3/ipa_elf_dump.h"

void __kabi_wrap_ipam_mutex_destroy(struct mutex * __kf_p0) {
    (mutex_destroy)(__kf_p0);
}

/* TU ipa_elf_dump | 1 static-inline wrappers | 0 asm helpers | tracepoints=false */
