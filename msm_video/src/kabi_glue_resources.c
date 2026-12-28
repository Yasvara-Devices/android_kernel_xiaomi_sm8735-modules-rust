/* Auto-generated per-TU Layer-2 Kernel ABI C glue: msm_video::resources */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/sort.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/clk.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/pm_runtime.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/pm_domain.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/pm_opp.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/reset.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/interconnect.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/soc/qcom/llcc-qcom.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/soc/qcom/msm_mmrm.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/video-driver/driver/vidc/inc/msm_vidc_core.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/video-driver/driver/vidc/inc/msm_vidc_power.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/video-driver/driver/vidc/inc/msm_vidc_driver.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/video-driver/driver/platform/common/inc/msm_vidc_platform.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/video-driver/driver/vidc/inc/venus_hfi.h"

bool __kabi_wrap_msm_video_IS_ERR_OR_NULL(const void * __kf_p0) {
    return (IS_ERR_OR_NULL)(__kf_p0);
}

void __kabi_wrap_msm_video_clk_disable_unprepare(struct clk * __kf_p0) {
    (clk_disable_unprepare)(__kf_p0);
}

int __kabi_wrap_msm_video_clk_prepare_enable(struct clk * __kf_p0) {
    return (clk_prepare_enable)(__kf_p0);
}

struct reset_control * __kabi_wrap_msm_video_devm_reset_control_get(struct device * __kf_p0, const char * __kf_p1) {
    return (devm_reset_control_get)(__kf_p0, __kf_p1);
}

struct reset_control * __kabi_wrap_msm_video_devm_reset_control_get_exclusive_released(struct device * __kf_p0, const char * __kf_p1) {
    return (devm_reset_control_get_exclusive_released)(__kf_p0, __kf_p1);
}

u32 __kabi_wrap_msm_video_get_type_frm_name(const char * __kf_p0) {
    return (get_type_frm_name)(__kf_p0);
}

bool __kabi_wrap_msm_video_is_sys_cache_present(struct msm_vidc_core * __kf_p0) {
    return (is_sys_cache_present)(__kf_p0);
}

int __kabi_wrap_msm_video_pm_runtime_get_sync(struct device * __kf_p0) {
    return (pm_runtime_get_sync)(__kf_p0);
}

int __kabi_wrap_msm_video_pm_runtime_put_sync(struct device * __kf_p0) {
    return (pm_runtime_put_sync)(__kf_p0);
}

void __kabi_asm_msm_video_resources_7(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"msm_video/../msm_video/driver/vidc/src/resources.c\"; .popsection; .long 14472b - .; .short 51; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_msm_video_resources_8(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"msm_video/../msm_video/driver/vidc/src/resources.c\"; .popsection; .long 14472b - .; .short 1529; .short 0; .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

/* TU resources | 9 static-inline wrappers | 2 asm helpers | tracepoints=false */
