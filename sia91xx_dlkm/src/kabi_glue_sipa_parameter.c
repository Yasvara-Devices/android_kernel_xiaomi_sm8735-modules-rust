/* Auto-generated per-TU Layer-2 Kernel ABI C glue: sia91xx_dlkm::sipa_parameter */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/out/target/product/onyx/obj/KERNEL_OBJ/include/generated/uapi/linux/version.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/firmware.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/audio-kernel/asoc/codecs/sia91xx/sipa_tuning_if.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/audio-kernel/asoc/codecs/sia91xx/sipa_parameter.h"

void __kabi_wrap_sia91xx_dlkm___mutex_init(struct mutex * __kf_p0, const char * __kf_p1, struct lock_class_key * __kf_p2) {
    (__mutex_init)(__kf_p0, __kf_p1, __kf_p2);
}

uint32_t __kabi_wrap_sia91xx_dlkm_crc32(uint8_t * __kf_p0, uint32_t __kf_p1) {
    return (crc32)(__kf_p0, __kf_p1);
}

unsigned long __kabi_wrap_sia91xx_dlkm_msecs_to_jiffies(const unsigned int __kf_p0) {
    return (msecs_to_jiffies)(__kf_p0);
}

/* TU sipa_parameter | 3 static-inline wrappers | 0 asm helpers | tracepoints=false */
