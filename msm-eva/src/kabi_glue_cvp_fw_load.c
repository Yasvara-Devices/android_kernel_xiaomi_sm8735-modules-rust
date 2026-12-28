/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_eva::cvp_fw_load */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/of.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/pm_qos.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/platform_device.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/out/target/product/onyx/obj/KERNEL_OBJ/include/generated/uapi/linux/version.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/firmware/qcom/qcom_scm.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/eva-kernel/msm/eva/msm_cvp_debug.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/eva-kernel/msm/eva/cvp_core_hfi.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/of_address.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/firmware.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/soc/qcom/mdt_loader.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/eva-kernel/msm/eva/cvp_dump.h"

int __kabi_wrap_msm_eva_md_eva_dump(const char * __kf_p0, u64 __kf_p1, u64 __kf_p2, u64 __kf_p3) {
    return (md_eva_dump)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

resource_size_t __kabi_wrap_msm_eva_resource_size(const struct resource * __kf_p0) {
    return (resource_size)(__kf_p0);
}

/* TU cvp_fw_load | 2 static-inline wrappers | 0 asm helpers | tracepoints=false */
