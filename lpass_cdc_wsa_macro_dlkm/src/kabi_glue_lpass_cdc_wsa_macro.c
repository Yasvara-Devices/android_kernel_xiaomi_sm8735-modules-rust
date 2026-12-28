/* Auto-generated per-TU Layer-2 Kernel ABI C glue: lpass_cdc_wsa_macro_dlkm::lpass_cdc_wsa_macro */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/io.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/platform_device.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/clk.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/thermal.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/pm_runtime.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/sound/soc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/sound/pcm_params.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/sound/tlv.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/audio-kernel/include/soc/swr-common.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/audio-kernel/include/soc/swr-wcd.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/audio-kernel/include/asoc/msm-cdc-pinctrl.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/audio-kernel/asoc/codecs/lpass-cdc/lpass-cdc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/audio-kernel/asoc/codecs/lpass-cdc/lpass-cdc-comp.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/audio-kernel/asoc/codecs/lpass-cdc/lpass-cdc-registers.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/audio-kernel/asoc/codecs/lpass-cdc/lpass-cdc-wsa-macro.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/audio-kernel/asoc/codecs/lpass-cdc/lpass-cdc-clk-rsc.h"

void __kabi_wrap_lpass_cdc_wsa_macro_dlkm_INIT_LIST_HEAD(struct list_head * __kf_p0) {
    (INIT_LIST_HEAD)(__kf_p0);
}

int __kabi_wrap_lpass_cdc_wsa_macro_dlkm___ilog2_u32(u32 __kf_p0) {
    return (__ilog2_u32)(__kf_p0);
}

int __kabi_wrap_lpass_cdc_wsa_macro_dlkm___ilog2_u64(u64 __kf_p0) {
    return (__ilog2_u64)(__kf_p0);
}

void __kabi_wrap_lpass_cdc_wsa_macro_dlkm___init_work(struct work_struct * __kf_p0, int __kf_p1) {
    (__init_work)(__kf_p0, __kf_p1);
}

void __kabi_wrap_lpass_cdc_wsa_macro_dlkm___mutex_init(struct mutex * __kf_p0, const char * __kf_p1, struct lock_class_key * __kf_p2) {
    (__mutex_init)(__kf_p0, __kf_p1, __kf_p2);
}

unsigned long __kabi_wrap_lpass_cdc_wsa_macro_dlkm___roundup_pow_of_two(unsigned long __kf_p0) {
    return (__roundup_pow_of_two)(__kf_p0);
}

void __kabi_wrap_lpass_cdc_wsa_macro_dlkm_clear_bit(long __kf_p0, volatile unsigned long * __kf_p1) {
    (clear_bit)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_lpass_cdc_wsa_macro_dlkm_const_test_bit(unsigned long __kf_p0, const volatile unsigned long * __kf_p1) {
    return (const_test_bit)(__kf_p0, __kf_p1);
}

void * __kabi_wrap_lpass_cdc_wsa_macro_dlkm_dev_get_drvdata(const struct device * __kf_p0) {
    return (dev_get_drvdata)(__kf_p0);
}

void __kabi_wrap_lpass_cdc_wsa_macro_dlkm_dev_set_drvdata(struct device * __kf_p0, void * __kf_p1) {
    (dev_set_drvdata)(__kf_p0, __kf_p1);
}

void * __kabi_wrap_lpass_cdc_wsa_macro_dlkm_devm_kzalloc(struct device * __kf_p0, size_t __kf_p1, gfp_t __kf_p2) {
    return (devm_kzalloc)(__kf_p0, __kf_p1, __kf_p2);
}

unsigned long __kabi_wrap_lpass_cdc_wsa_macro_dlkm_find_next_bit(const unsigned long * __kf_p0, unsigned long __kf_p1, unsigned long __kf_p2) {
    return (find_next_bit)(__kf_p0, __kf_p1, __kf_p2);
}

bool __kabi_wrap_lpass_cdc_wsa_macro_dlkm_generic_test_bit(unsigned long __kf_p0, const volatile unsigned long * __kf_p1) {
    return (generic_test_bit)(__kf_p0, __kf_p1);
}

u32 __kabi_wrap_lpass_cdc_wsa_macro_dlkm_ioread32(const volatile void * __kf_p0) {
    return (ioread32)(__kf_p0);
}

void __kabi_wrap_lpass_cdc_wsa_macro_dlkm_iowrite32(u32 __kf_p0, volatile void * __kf_p1) {
    (iowrite32)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_lpass_cdc_wsa_macro_dlkm_mem_alloc_profiling_enabled(void) {
    return (mem_alloc_profiling_enabled)();
}

unsigned long __kabi_wrap_lpass_cdc_wsa_macro_dlkm_msecs_to_jiffies(const unsigned int __kf_p0) {
    return (msecs_to_jiffies)(__kf_p0);
}

void __kabi_wrap_lpass_cdc_wsa_macro_dlkm_mutex_destroy(struct mutex * __kf_p0) {
    (mutex_destroy)(__kf_p0);
}

struct device_node * __kabi_wrap_lpass_cdc_wsa_macro_dlkm_of_parse_phandle(const struct device_node * __kf_p0, const char * __kf_p1, int __kf_p2) {
    return (of_parse_phandle)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_lpass_cdc_wsa_macro_dlkm_of_property_read_u32(const struct device_node * __kf_p0, const char * __kf_p1, u32 * __kf_p2) {
    return (of_property_read_u32)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_lpass_cdc_wsa_macro_dlkm_of_property_read_u32_array(const struct device_node * __kf_p0, const char * __kf_p1, u32 * __kf_p2, size_t __kf_p3) {
    return (of_property_read_u32_array)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

unsigned int __kabi_wrap_lpass_cdc_wsa_macro_dlkm_params_channels(const struct snd_pcm_hw_params * __kf_p0) {
    return (params_channels)(__kf_p0);
}

unsigned int __kabi_wrap_lpass_cdc_wsa_macro_dlkm_params_rate(const struct snd_pcm_hw_params * __kf_p0) {
    return (params_rate)(__kf_p0);
}

int __kabi_wrap_lpass_cdc_wsa_macro_dlkm_params_width(const struct snd_pcm_hw_params * __kf_p0) {
    return (params_width)(__kf_p0);
}

void __kabi_wrap_lpass_cdc_wsa_macro_dlkm_pm_runtime_disable(struct device * __kf_p0) {
    (pm_runtime_disable)(__kf_p0);
}

bool __kabi_wrap_lpass_cdc_wsa_macro_dlkm_pm_runtime_enabled(struct device * __kf_p0) {
    return (pm_runtime_enabled)(__kf_p0);
}

int __kabi_wrap_lpass_cdc_wsa_macro_dlkm_pm_runtime_get_sync(struct device * __kf_p0) {
    return (pm_runtime_get_sync)(__kf_p0);
}

void __kabi_wrap_lpass_cdc_wsa_macro_dlkm_pm_runtime_mark_last_busy(struct device * __kf_p0) {
    (pm_runtime_mark_last_busy)(__kf_p0);
}

int __kabi_wrap_lpass_cdc_wsa_macro_dlkm_pm_runtime_put_autosuspend(struct device * __kf_p0) {
    return (pm_runtime_put_autosuspend)(__kf_p0);
}

int __kabi_wrap_lpass_cdc_wsa_macro_dlkm_pm_runtime_set_suspended(struct device * __kf_p0) {
    return (pm_runtime_set_suspended)(__kf_p0);
}

bool __kabi_wrap_lpass_cdc_wsa_macro_dlkm_pm_runtime_suspended(struct device * __kf_p0) {
    return (pm_runtime_suspended)(__kf_p0);
}

void __kabi_wrap_lpass_cdc_wsa_macro_dlkm_pm_runtime_use_autosuspend(struct device * __kf_p0) {
    (pm_runtime_use_autosuspend)(__kf_p0);
}

void __kabi_wrap_lpass_cdc_wsa_macro_dlkm_pm_suspend_ignore_children(struct device * __kf_p0, bool __kf_p1) {
    (pm_suspend_ignore_children)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_lpass_cdc_wsa_macro_dlkm_queue_delayed_work(struct workqueue_struct * __kf_p0, struct delayed_work * __kf_p1, unsigned long __kf_p2) {
    return (queue_delayed_work)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_lpass_cdc_wsa_macro_dlkm_regmap_update_bits(struct regmap * __kf_p0, unsigned int __kf_p1, unsigned int __kf_p2, unsigned int __kf_p3) {
    return (regmap_update_bits)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

bool __kabi_wrap_lpass_cdc_wsa_macro_dlkm_schedule_work(struct work_struct * __kf_p0) {
    return (schedule_work)(__kf_p0);
}

void __kabi_wrap_lpass_cdc_wsa_macro_dlkm_set_bit(long __kf_p0, volatile unsigned long * __kf_p1) {
    (set_bit)(__kf_p0, __kf_p1);
}

struct delayed_work * __kabi_wrap_lpass_cdc_wsa_macro_dlkm_to_delayed_work(struct work_struct * __kf_p0) {
    return (to_delayed_work)(__kf_p0);
}

void __kabi_wrap_lpass_cdc_wsa_macro_dlkm_usleep_range(unsigned long __kf_p0, unsigned long __kf_p1) {
    (usleep_range)(__kf_p0, __kf_p1);
}

/* TU lpass_cdc_wsa_macro | 39 static-inline wrappers | 0 asm helpers | tracepoints=false */
