/* Auto-generated per-TU Layer-2 Kernel ABI C glue: hdmi_dlkm::msm_hdmi_codec_rx */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/platform_device.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/of_device.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/of_platform.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/out/target/product/onyx/obj/KERNEL_OBJ/include/generated/uapi/linux/version.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/sound/core.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/sound/pcm.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/sound/soc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/mm-drivers/msm_ext_display/include/msm_ext_display.h"

int __kabi_wrap_hdmi_dlkm___ilog2_u32(u32 __kf_p0) {
    return (__ilog2_u32)(__kf_p0);
}

int __kabi_wrap_hdmi_dlkm___ilog2_u64(u64 __kf_p0) {
    return (__ilog2_u64)(__kf_p0);
}

void __kabi_wrap_hdmi_dlkm___mutex_init(struct mutex * __kf_p0, const char * __kf_p1, struct lock_class_key * __kf_p2) {
    (__mutex_init)(__kf_p0, __kf_p1, __kf_p2);
}

unsigned long __kabi_wrap_hdmi_dlkm___roundup_pow_of_two(unsigned long __kf_p0) {
    return (__roundup_pow_of_two)(__kf_p0);
}

void * __kabi_wrap_hdmi_dlkm__kzalloc_noprof(size_t __kf_p0, gfp_t __kf_p1, kmalloc_token_t __kf_p2) {
    return (_kzalloc_noprof)(__kf_p0, __kf_p1, __kf_p2);
}

void * __kabi_wrap_hdmi_dlkm_dev_get_drvdata(const struct device * __kf_p0) {
    return (dev_get_drvdata)(__kf_p0);
}

const char * __kabi_wrap_hdmi_dlkm_dev_name(const struct device * __kf_p0) {
    return (dev_name)(__kf_p0);
}

void __kabi_wrap_hdmi_dlkm_dev_set_drvdata(struct device * __kf_p0, void * __kf_p1) {
    (dev_set_drvdata)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_hdmi_dlkm_mem_alloc_profiling_enabled(void) {
    return (mem_alloc_profiling_enabled)();
}

void __kabi_wrap_hdmi_dlkm_mutex_destroy(struct mutex * __kf_p0) {
    (mutex_destroy)(__kf_p0);
}

unsigned int __kabi_wrap_hdmi_dlkm_params_channels(const struct snd_pcm_hw_params * __kf_p0) {
    return (params_channels)(__kf_p0);
}

unsigned int __kabi_wrap_hdmi_dlkm_params_rate(const struct snd_pcm_hw_params * __kf_p0) {
    return (params_rate)(__kf_p0);
}

void * __kabi_wrap_hdmi_dlkm_snd_soc_component_get_drvdata(struct snd_soc_component * __kf_p0) {
    return (snd_soc_component_get_drvdata)(__kf_p0);
}

int __kabi_wrap_hdmi_dlkm_snd_soc_set_runtime_hwparams(struct snd_pcm_substream * __kf_p0, const struct snd_pcm_hardware * __kf_p1) {
    return (snd_soc_set_runtime_hwparams)(__kf_p0, __kf_p1);
}

struct snd_soc_pcm_runtime * __kabi_wrap_hdmi_dlkm_snd_soc_substream_to_rtd(const struct snd_pcm_substream * __kf_p0) {
    return (snd_soc_substream_to_rtd)(__kf_p0);
}

/* TU msm_hdmi_codec_rx | 15 static-inline wrappers | 0 asm helpers | tracepoints=false */
