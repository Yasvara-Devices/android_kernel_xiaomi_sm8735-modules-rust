/* Auto-generated per-TU Layer-2 Kernel ABI C glue: lpass_cdc_dlkm::lpass_cdc */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/of_platform.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/io.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/platform_device.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/delay.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/clk.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/audio-kernel/include/soc/snd_event.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/pm_runtime.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/audio-kernel/include/soc/swr-common.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/audio-kernel/include/dsp/digital-cdc-rsc-mgr.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/audio-kernel/asoc/codecs/lpass-cdc/lpass-cdc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/audio-kernel/asoc/codecs/lpass-cdc/internal.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/audio-kernel/asoc/codecs/lpass-cdc/lpass-cdc-clk-rsc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/qti-regmap-debugfs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/proc_fs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/audio-kernel/asoc/codecs/typec_analog_acc.h"

void __kabi_wrap_lpass_cdc_dlkm_INIT_LIST_HEAD(struct list_head * __kf_p0) {
    (INIT_LIST_HEAD)(__kf_p0);
}

bool __kabi_wrap_lpass_cdc_dlkm_IS_ERR_OR_NULL(const void * __kf_p0) {
    return (IS_ERR_OR_NULL)(__kf_p0);
}

void __kabi_wrap_lpass_cdc_dlkm___init_work(struct work_struct * __kf_p0, int __kf_p1) {
    (__init_work)(__kf_p0, __kf_p1);
}

void __kabi_wrap_lpass_cdc_dlkm___mutex_init(struct mutex * __kf_p0, const char * __kf_p1, struct lock_class_key * __kf_p2) {
    (__mutex_init)(__kf_p0, __kf_p1, __kf_p2);
}

void * __kabi_wrap_lpass_cdc_dlkm__kzalloc_noprof(size_t __kf_p0, gfp_t __kf_p1, kmalloc_token_t __kf_p2) {
    return (_kzalloc_noprof)(__kf_p0, __kf_p1, __kf_p2);
}

unsigned long __kabi_wrap_lpass_cdc_dlkm_copy_to_user(void * __kf_p0, const void * __kf_p1, unsigned long __kf_p2) {
    return (copy_to_user)(__kf_p0, __kf_p1, __kf_p2);
}

void * __kabi_wrap_lpass_cdc_dlkm_dev_get_drvdata(const struct device * __kf_p0) {
    return (dev_get_drvdata)(__kf_p0);
}

void __kabi_wrap_lpass_cdc_dlkm_dev_set_drvdata(struct device * __kf_p0, void * __kf_p1) {
    (dev_set_drvdata)(__kf_p0, __kf_p1);
}

void * __kabi_wrap_lpass_cdc_dlkm_devm_kzalloc(struct device * __kf_p0, size_t __kf_p1, gfp_t __kf_p2) {
    return (devm_kzalloc)(__kf_p0, __kf_p1, __kf_p2);
}

struct inode * __kabi_wrap_lpass_cdc_dlkm_file_inode(const struct file * __kf_p0) {
    return (file_inode)(__kf_p0);
}

u32 __kabi_wrap_lpass_cdc_dlkm_ioread32(const volatile void * __kf_p0) {
    return (ioread32)(__kf_p0);
}

void __kabi_wrap_lpass_cdc_dlkm_iowrite32(u32 __kf_p0, volatile void * __kf_p1) {
    (iowrite32)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_lpass_cdc_dlkm_mem_alloc_profiling_enabled(void) {
    return (mem_alloc_profiling_enabled)();
}

void __kabi_wrap_lpass_cdc_dlkm_mutex_destroy(struct mutex * __kf_p0) {
    (mutex_destroy)(__kf_p0);
}

int __kabi_wrap_lpass_cdc_dlkm_of_property_read_u32(const struct device_node * __kf_p0, const char * __kf_p1, u32 * __kf_p2) {
    return (of_property_read_u32)(__kf_p0, __kf_p1, __kf_p2);
}

void * __kabi_wrap_lpass_cdc_dlkm_pde_data(const struct inode * __kf_p0) {
    return (pde_data)(__kf_p0);
}

int __kabi_wrap_lpass_cdc_dlkm_pm_runtime_get_sync(struct device * __kf_p0) {
    return (pm_runtime_get_sync)(__kf_p0);
}

void __kabi_wrap_lpass_cdc_dlkm_pm_runtime_mark_last_busy(struct device * __kf_p0) {
    (pm_runtime_mark_last_busy)(__kf_p0);
}

int __kabi_wrap_lpass_cdc_dlkm_pm_runtime_put_autosuspend(struct device * __kf_p0) {
    return (pm_runtime_put_autosuspend)(__kf_p0);
}

bool __kabi_wrap_lpass_cdc_dlkm_schedule_work(struct work_struct * __kf_p0) {
    return (schedule_work)(__kf_p0);
}

void * __kabi_wrap_lpass_cdc_dlkm_snd_soc_component_get_drvdata(struct snd_soc_component * __kf_p0) {
    return (snd_soc_component_get_drvdata)(__kf_p0);
}

void __kabi_wrap_lpass_cdc_dlkm_usleep_range(unsigned long __kf_p0, unsigned long __kf_p1) {
    (usleep_range)(__kf_p0, __kf_p1);
}

/* TU lpass_cdc | 22 static-inline wrappers | 0 asm helpers | tracepoints=false */
