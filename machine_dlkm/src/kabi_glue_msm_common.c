/* Auto-generated per-TU Layer-2 Kernel ABI C glue: machine_dlkm::msm_common */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/gpio.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/of_gpio.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/platform_device.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/of_device.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/out/target/product/onyx/obj/KERNEL_OBJ/include/generated/uapi/linux/version.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/sound/control.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/sound/core.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/sound/soc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/sound/pcm_params.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/audio-kernel/include/asoc/msm-cdc-pinctrl.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/audio-kernel/include/dsp/spf-core.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/audio-kernel/include/dsp/msm_audio_ion.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/audio-kernel/include/dsp/audio_prm.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/audio-kernel/include/dsp/digital-cdc-rsc-mgr.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/audio-kernel/asoc/msm_common.h"

void __kabi_wrap_machine_dlkm___mutex_init(struct mutex * __kf_p0, const char * __kf_p1, struct lock_class_key * __kf_p2) {
    (__mutex_init)(__kf_p0, __kf_p1, __kf_p2);
}

void * __kabi_wrap_machine_dlkm__kmalloc_array_noprof(size_t __kf_p0, size_t __kf_p1, gfp_t __kf_p2, kmalloc_token_t __kf_p3) {
    return (_kmalloc_array_noprof)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void * __kabi_wrap_machine_dlkm__kzalloc_noprof(size_t __kf_p0, gfp_t __kf_p1, kmalloc_token_t __kf_p2) {
    return (_kzalloc_noprof)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_machine_dlkm_atomic_dec(atomic_t * __kf_p0) {
    (atomic_dec)(__kf_p0);
}

void __kabi_wrap_machine_dlkm_atomic_inc(atomic_t * __kf_p0) {
    (atomic_inc)(__kf_p0);
}

int __kabi_wrap_machine_dlkm_atomic_read(const atomic_t * __kf_p0) {
    return (atomic_read)(__kf_p0);
}

void __kabi_wrap_machine_dlkm_atomic_set(atomic_t * __kf_p0, int __kf_p1) {
    (atomic_set)(__kf_p0, __kf_p1);
}

int __kabi_wrap_machine_dlkm_dev_pm_qos_request_active(struct dev_pm_qos_request * __kf_p0) {
    return (dev_pm_qos_request_active)(__kf_p0);
}

void * __kabi_wrap_machine_dlkm_devm_kcalloc(struct device * __kf_p0, size_t __kf_p1, size_t __kf_p2, gfp_t __kf_p3) {
    return (devm_kcalloc)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void * __kabi_wrap_machine_dlkm_devm_kzalloc(struct device * __kf_p0, size_t __kf_p1, gfp_t __kf_p2) {
    return (devm_kzalloc)(__kf_p0, __kf_p1, __kf_p2);
}

unsigned long __kabi_wrap_machine_dlkm_find_next_bit(const unsigned long * __kf_p0, unsigned long __kf_p1, unsigned long __kf_p2) {
    return (find_next_bit)(__kf_p0, __kf_p1, __kf_p2);
}

bool __kabi_wrap_machine_dlkm_mem_alloc_profiling_enabled(void) {
    return (mem_alloc_profiling_enabled)();
}

void __kabi_wrap_machine_dlkm_mutex_destroy(struct mutex * __kf_p0) {
    (mutex_destroy)(__kf_p0);
}

unsigned int __kabi_wrap_machine_dlkm_num_possible_cpus(void) {
    return (num_possible_cpus)();
}

struct device_node * __kabi_wrap_machine_dlkm_of_parse_phandle(const struct device_node * __kf_p0, const char * __kf_p1, int __kf_p2) {
    return (of_parse_phandle)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_machine_dlkm_of_property_read_u32(const struct device_node * __kf_p0, const char * __kf_p1, u32 * __kf_p2) {
    return (of_property_read_u32)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_machine_dlkm_of_property_read_u32_array(const struct device_node * __kf_p0, const char * __kf_p1, u32 * __kf_p2, size_t __kf_p3) {
    return (of_property_read_u32_array)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

snd_pcm_format_t __kabi_wrap_machine_dlkm_params_format(const struct snd_pcm_hw_params * __kf_p0) {
    return (params_format)(__kf_p0);
}

unsigned int __kabi_wrap_machine_dlkm_params_rate(const struct snd_pcm_hw_params * __kf_p0) {
    return (params_rate)(__kf_p0);
}

int __kabi_wrap_machine_dlkm_snd_soc_set_runtime_hwparams(struct snd_pcm_substream * __kf_p0, const struct snd_pcm_hardware * __kf_p1) {
    return (snd_soc_set_runtime_hwparams)(__kf_p0, __kf_p1);
}

int __kabi_wrap_machine_dlkm_sysfs_create_file(struct kobject * __kf_p0, const struct attribute * __kf_p1) {
    return (sysfs_create_file)(__kf_p0, __kf_p1);
}

/* TU msm_common | 21 static-inline wrappers | 0 asm helpers | tracepoints=false */
