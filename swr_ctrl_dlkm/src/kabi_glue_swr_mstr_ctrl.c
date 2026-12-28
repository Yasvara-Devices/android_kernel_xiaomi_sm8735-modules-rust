/* Auto-generated per-TU Layer-2 Kernel ABI C glue: swr_ctrl_dlkm::swr_mstr_ctrl */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/irq.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/interrupt.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/platform_device.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/kthread.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/clk.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/gpio.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/of_gpio.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/pm_runtime.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/audio-kernel/include/soc/soundwire.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/audio-kernel/include/soc/swr-common.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/audio-kernel/include/dsp/msm-audio-event-notify.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/audio-kernel/soc/swr-mstr-registers.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/audio-kernel/soc/swr-slave-registers.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/audio-kernel/include/dsp/digital-cdc-rsc-mgr.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/audio-kernel/soc/swr-mstr-ctrl.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/proc_fs.h"

void __kabi_wrap_swr_ctrl_dlkm_INIT_LIST_HEAD(struct list_head * __kf_p0) {
    (INIT_LIST_HEAD)(__kf_p0);
}

void __kabi_wrap_swr_ctrl_dlkm___init_work(struct work_struct * __kf_p0, int __kf_p1) {
    (__init_work)(__kf_p0, __kf_p1);
}

void __kabi_wrap_swr_ctrl_dlkm___mutex_init(struct mutex * __kf_p0, const char * __kf_p1, struct lock_class_key * __kf_p2) {
    (__mutex_init)(__kf_p0, __kf_p1, __kf_p2);
}

void * __kabi_wrap_swr_ctrl_dlkm__kmalloc_array_noprof(size_t __kf_p0, size_t __kf_p1, gfp_t __kf_p2, kmalloc_token_t __kf_p3) {
    return (_kmalloc_array_noprof)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void * __kabi_wrap_swr_ctrl_dlkm__kzalloc_noprof(size_t __kf_p0, gfp_t __kf_p1, kmalloc_token_t __kf_p2) {
    return (_kzalloc_noprof)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_swr_ctrl_dlkm_clear_bit(long __kf_p0, volatile unsigned long * __kf_p1) {
    (clear_bit)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_swr_ctrl_dlkm_const_test_bit(unsigned long __kf_p0, const volatile unsigned long * __kf_p1) {
    return (const_test_bit)(__kf_p0, __kf_p1);
}

unsigned long __kabi_wrap_swr_ctrl_dlkm_copy_from_user(void * __kf_p0, const void * __kf_p1, unsigned long __kf_p2) {
    return (copy_from_user)(__kf_p0, __kf_p1, __kf_p2);
}

unsigned long __kabi_wrap_swr_ctrl_dlkm_copy_to_user(void * __kf_p0, const void * __kf_p1, unsigned long __kf_p2) {
    return (copy_to_user)(__kf_p0, __kf_p1, __kf_p2);
}

void * __kabi_wrap_swr_ctrl_dlkm_dev_get_platdata(const struct device * __kf_p0) {
    return (dev_get_platdata)(__kf_p0);
}

const char * __kabi_wrap_swr_ctrl_dlkm_dev_name(const struct device * __kf_p0) {
    return (dev_name)(__kf_p0);
}

int __kabi_wrap_swr_ctrl_dlkm_device_init_wakeup(struct device * __kf_p0, bool __kf_p1) {
    return (device_init_wakeup)(__kf_p0, __kf_p1);
}

void * __kabi_wrap_swr_ctrl_dlkm_devm_kcalloc(struct device * __kf_p0, size_t __kf_p1, size_t __kf_p2, gfp_t __kf_p3) {
    return (devm_kcalloc)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void * __kabi_wrap_swr_ctrl_dlkm_devm_kzalloc(struct device * __kf_p0, size_t __kf_p1, gfp_t __kf_p2) {
    return (devm_kzalloc)(__kf_p0, __kf_p1, __kf_p2);
}

struct inode * __kabi_wrap_swr_ctrl_dlkm_file_inode(const struct file * __kf_p0) {
    return (file_inode)(__kf_p0);
}

bool __kabi_wrap_swr_ctrl_dlkm_generic_test_bit(unsigned long __kf_p0, const volatile unsigned long * __kf_p1) {
    return (generic_test_bit)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_swr_ctrl_dlkm_gpio_is_valid(int __kf_p0) {
    return (gpio_is_valid)(__kf_p0);
}

int __kabi_wrap_swr_ctrl_dlkm_gpio_to_irq(unsigned int __kf_p0) {
    return (gpio_to_irq)(__kf_p0);
}

u32 __kabi_wrap_swr_ctrl_dlkm_ioread32(const volatile void * __kf_p0) {
    return (ioread32)(__kf_p0);
}

void __kabi_wrap_swr_ctrl_dlkm_iowrite32(u32 __kf_p0, volatile void * __kf_p1) {
    (iowrite32)(__kf_p0, __kf_p1);
}

unsigned int __kabi_wrap_swr_ctrl_dlkm_irq_find_mapping(struct irq_domain * __kf_p0, irq_hw_number_t __kf_p1) {
    return (irq_find_mapping)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_swr_ctrl_dlkm_irqd_irq_disabled(struct irq_data * __kf_p0) {
    return (irqd_irq_disabled)(__kf_p0);
}

void __kabi_wrap_swr_ctrl_dlkm_irqd_set_trigger_type(struct irq_data * __kf_p0, u32 __kf_p1) {
    (irqd_set_trigger_type)(__kf_p0, __kf_p1);
}

int __kabi_wrap_swr_ctrl_dlkm_kstrtou32(const char * __kf_p0, unsigned int __kf_p1, u32 * __kf_p2) {
    return (kstrtou32)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_swr_ctrl_dlkm_list_add(struct list_head * __kf_p0, struct list_head * __kf_p1) {
    (list_add)(__kf_p0, __kf_p1);
}

void __kabi_wrap_swr_ctrl_dlkm_list_del(struct list_head * __kf_p0) {
    (list_del)(__kf_p0);
}

int __kabi_wrap_swr_ctrl_dlkm_list_is_head(const struct list_head * __kf_p0, const struct list_head * __kf_p1) {
    return (list_is_head)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_swr_ctrl_dlkm_mem_alloc_profiling_enabled(void) {
    return (mem_alloc_profiling_enabled)();
}

unsigned long __kabi_wrap_swr_ctrl_dlkm_msecs_to_jiffies(const unsigned int __kf_p0) {
    return (msecs_to_jiffies)(__kf_p0);
}

void __kabi_wrap_swr_ctrl_dlkm_mutex_destroy(struct mutex * __kf_p0) {
    (mutex_destroy)(__kf_p0);
}

int __kabi_wrap_swr_ctrl_dlkm_of_property_read_u32(const struct device_node * __kf_p0, const char * __kf_p1, u32 * __kf_p2) {
    return (of_property_read_u32)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_swr_ctrl_dlkm_of_property_read_u32_array(const struct device_node * __kf_p0, const char * __kf_p1, u32 * __kf_p2, size_t __kf_p3) {
    return (of_property_read_u32_array)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void * __kabi_wrap_swr_ctrl_dlkm_pde_data(const struct inode * __kf_p0) {
    return (pde_data)(__kf_p0);
}

void * __kabi_wrap_swr_ctrl_dlkm_platform_get_drvdata(const struct platform_device * __kf_p0) {
    return (platform_get_drvdata)(__kf_p0);
}

void __kabi_wrap_swr_ctrl_dlkm_platform_set_drvdata(struct platform_device * __kf_p0, void * __kf_p1) {
    (platform_set_drvdata)(__kf_p0, __kf_p1);
}

int __kabi_wrap_swr_ctrl_dlkm_pm_request_autosuspend(struct device * __kf_p0) {
    return (pm_request_autosuspend)(__kf_p0);
}

void __kabi_wrap_swr_ctrl_dlkm_pm_runtime_disable(struct device * __kf_p0) {
    (pm_runtime_disable)(__kf_p0);
}

bool __kabi_wrap_swr_ctrl_dlkm_pm_runtime_enabled(struct device * __kf_p0) {
    return (pm_runtime_enabled)(__kf_p0);
}

int __kabi_wrap_swr_ctrl_dlkm_pm_runtime_get_sync(struct device * __kf_p0) {
    return (pm_runtime_get_sync)(__kf_p0);
}

void __kabi_wrap_swr_ctrl_dlkm_pm_runtime_mark_last_busy(struct device * __kf_p0) {
    (pm_runtime_mark_last_busy)(__kf_p0);
}

int __kabi_wrap_swr_ctrl_dlkm_pm_runtime_put_autosuspend(struct device * __kf_p0) {
    return (pm_runtime_put_autosuspend)(__kf_p0);
}

int __kabi_wrap_swr_ctrl_dlkm_pm_runtime_set_active(struct device * __kf_p0) {
    return (pm_runtime_set_active)(__kf_p0);
}

int __kabi_wrap_swr_ctrl_dlkm_pm_runtime_set_suspended(struct device * __kf_p0) {
    return (pm_runtime_set_suspended)(__kf_p0);
}

int __kabi_wrap_swr_ctrl_dlkm_pm_runtime_suspend(struct device * __kf_p0) {
    return (pm_runtime_suspend)(__kf_p0);
}

bool __kabi_wrap_swr_ctrl_dlkm_pm_runtime_suspended(struct device * __kf_p0) {
    return (pm_runtime_suspended)(__kf_p0);
}

void __kabi_wrap_swr_ctrl_dlkm_pm_runtime_use_autosuspend(struct device * __kf_p0) {
    (pm_runtime_use_autosuspend)(__kf_p0);
}

void __kabi_wrap_swr_ctrl_dlkm_reinit_completion(struct completion * __kf_p0) {
    (reinit_completion)(__kf_p0);
}

bool __kabi_wrap_swr_ctrl_dlkm_schedule_work(struct work_struct * __kf_p0) {
    return (schedule_work)(__kf_p0);
}

void __kabi_wrap_swr_ctrl_dlkm_set_bit(long __kf_p0, volatile unsigned long * __kf_p1) {
    (set_bit)(__kf_p0, __kf_p1);
}

void * __kabi_wrap_swr_ctrl_dlkm_swr_get_ctrl_data(const struct swr_master * __kf_p0) {
    return (swr_get_ctrl_data)(__kf_p0);
}

void __kabi_wrap_swr_ctrl_dlkm_swr_set_ctrl_data(struct swr_master * __kf_p0, void * __kf_p1) {
    (swr_set_ctrl_data)(__kf_p0, __kf_p1);
}

void __kabi_wrap_swr_ctrl_dlkm_usleep_range(unsigned long __kf_p0, unsigned long __kf_p1) {
    (usleep_range)(__kf_p0, __kf_p1);
}

void __kabi_wrap_swr_ctrl_dlkm_t0_init_completion(struct completion * __kf_p0) {
    (init_completion)(__kf_p0);
}

/* TU swr_mstr_ctrl | 53 static-inline wrappers | 0 asm helpers | tracepoints=false */
