/* Auto-generated per-TU Layer-2 Kernel ABI C glue: icnss2::main */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/of_address.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/clk.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/iommu.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/of_platform.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/of_device.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/debugfs.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/regulator/consumer.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/delay.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/dma-mapping.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/etherdevice.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/of_irq.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/of_gpio.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/pm_runtime.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/soc/qcom/qmi.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/thermal.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/reboot.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/soc/qcom/memory_dump.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/soc/qcom/secure_buffer.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/soc/qcom/socinfo.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/soc/qcom/qcom_ramdump.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/soc/qcom/smem.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/soc/qcom/smem_state.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/remoteproc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/remoteproc/qcom_rproc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/soc/qcom/pdr.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/trace/hooks/remoteproc.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/nvmem-consumer.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/component.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/qcom-iommu-util.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/soc/qcom/of_common.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/platform/icnss2/main.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/platform/icnss2/qmi.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/platform/icnss2/debug.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/platform/icnss2/power.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/wlan/platform/icnss2/genl.h"

void __kabi_wrap_icnss2_INIT_LIST_HEAD(struct list_head * __kf_p0) {
    (INIT_LIST_HEAD)(__kf_p0);
}

bool __kabi_wrap_icnss2_IS_ERR_OR_NULL(const void * __kf_p0) {
    return (IS_ERR_OR_NULL)(__kf_p0);
}

void __kabi_wrap_icnss2___init_work(struct work_struct * __kf_p0, int __kf_p1) {
    (__init_work)(__kf_p0, __kf_p1);
}

void __kabi_wrap_icnss2___mutex_init(struct mutex * __kf_p0, const char * __kf_p1, struct lock_class_key * __kf_p2) {
    (__mutex_init)(__kf_p0, __kf_p1, __kf_p2);
}

void * __kabi_wrap_icnss2__kmalloc_array_noprof(size_t __kf_p0, size_t __kf_p1, gfp_t __kf_p2, kmalloc_token_t __kf_p3) {
    return (_kmalloc_array_noprof)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void * __kabi_wrap_icnss2__kmalloc_noprof(size_t __kf_p0, gfp_t __kf_p1, kmalloc_token_t __kf_p2) {
    return (_kmalloc_noprof)(__kf_p0, __kf_p1, __kf_p2);
}

void * __kabi_wrap_icnss2__kzalloc_noprof(size_t __kf_p0, gfp_t __kf_p1, kmalloc_token_t __kf_p2) {
    return (_kzalloc_noprof)(__kf_p0, __kf_p1, __kf_p2);
}

bool __kabi_wrap_icnss2_arch_irqs_disabled_flags(unsigned long __kf_p0) {
    return (arch_irqs_disabled_flags)(__kf_p0);
}

unsigned long __kabi_wrap_icnss2_arch_local_save_flags(void) {
    return (arch_local_save_flags)();
}

int __kabi_wrap_icnss2_atomic_dec_if_positive(atomic_t * __kf_p0) {
    return (atomic_dec_if_positive)(__kf_p0);
}

int __kabi_wrap_icnss2_atomic_dec_return(atomic_t * __kf_p0) {
    return (atomic_dec_return)(__kf_p0);
}

void __kabi_wrap_icnss2_atomic_inc(atomic_t * __kf_p0) {
    (atomic_inc)(__kf_p0);
}

bool __kabi_wrap_icnss2_atomic_inc_not_zero(atomic_t * __kf_p0) {
    return (atomic_inc_not_zero)(__kf_p0);
}

int __kabi_wrap_icnss2_atomic_inc_return(atomic_t * __kf_p0) {
    return (atomic_inc_return)(__kf_p0);
}

int __kabi_wrap_icnss2_atomic_read(const atomic_t * __kf_p0) {
    return (atomic_read)(__kf_p0);
}

void __kabi_wrap_icnss2_atomic_set(atomic_t * __kf_p0, int __kf_p1) {
    (atomic_set)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_icnss2_atomic_try_cmpxchg(atomic_t * __kf_p0, int * __kf_p1, int __kf_p2) {
    return (atomic_try_cmpxchg)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_icnss2_clear_bit(long __kf_p0, volatile unsigned long * __kf_p1) {
    (clear_bit)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_icnss2_const_test_bit(unsigned long __kf_p0, const volatile unsigned long * __kf_p1) {
    return (const_test_bit)(__kf_p0, __kf_p1);
}

void * __kabi_wrap_icnss2_dev_get_drvdata(const struct device * __kf_p0) {
    return (dev_get_drvdata)(__kf_p0);
}

const char * __kabi_wrap_icnss2_dev_name(const struct device * __kf_p0) {
    return (dev_name)(__kf_p0);
}

void __kabi_wrap_icnss2_dev_set_drvdata(struct device * __kf_p0, void * __kf_p1) {
    (dev_set_drvdata)(__kf_p0, __kf_p1);
}

int __kabi_wrap_icnss2_device_init_wakeup(struct device * __kf_p0, bool __kf_p1) {
    return (device_init_wakeup)(__kf_p0, __kf_p1);
}

void * __kabi_wrap_icnss2_devm_kcalloc(struct device * __kf_p0, size_t __kf_p1, size_t __kf_p2, gfp_t __kf_p3) {
    return (devm_kcalloc)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void * __kabi_wrap_icnss2_devm_kzalloc(struct device * __kf_p0, size_t __kf_p1, gfp_t __kf_p2) {
    return (devm_kzalloc)(__kf_p0, __kf_p1, __kf_p2);
}

void * __kabi_wrap_icnss2_dma_alloc_coherent(struct device * __kf_p0, size_t __kf_p1, dma_addr_t * __kf_p2, gfp_t __kf_p3) {
    return (dma_alloc_coherent)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_icnss2_dma_free_coherent(struct device * __kf_p0, size_t __kf_p1, void * __kf_p2, dma_addr_t __kf_p3) {
    (dma_free_coherent)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

int __kabi_wrap_icnss2_dma_mapping_error(struct device * __kf_p0, dma_addr_t __kf_p1) {
    return (dma_mapping_error)(__kf_p0, __kf_p1);
}

void * __kabi_wrap_icnss2_dmam_alloc_coherent(struct device * __kf_p0, size_t __kf_p1, dma_addr_t * __kf_p2, gfp_t __kf_p3) {
    return (dmam_alloc_coherent)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

bool __kabi_wrap_icnss2_generic_test_bit(unsigned long __kf_p0, const volatile unsigned long * __kf_p1) {
    return (generic_test_bit)(__kf_p0, __kf_p1);
}

struct task_struct * __kabi_wrap_icnss2_get_current(void) {
    return (get_current)();
}

int __kabi_wrap_icnss2_gpio_direction_output(unsigned int __kf_p0, int __kf_p1) {
    return (gpio_direction_output)(__kf_p0, __kf_p1);
}

int __kabi_wrap_icnss2_gpio_get_value(unsigned int __kf_p0) {
    return (gpio_get_value)(__kf_p0);
}

bool __kabi_wrap_icnss2_gpio_is_valid(int __kf_p0) {
    return (gpio_is_valid)(__kf_p0);
}

const char * __kabi_wrap_icnss2_icnss_gpio_bias_str(int __kf_p0) {
    return (icnss_gpio_bias_str)(__kf_p0);
}

const char * __kabi_wrap_icnss2_icnss_gpio_direction_str(int __kf_p0) {
    return (icnss_gpio_direction_str)(__kf_p0);
}

const char * __kabi_wrap_icnss2_icnss_gpio_intr_trigger_str(int __kf_p0) {
    return (icnss_gpio_intr_trigger_str)(__kf_p0);
}

const char * __kabi_wrap_icnss2_icnss_gpio_name_str(int __kf_p0) {
    return (icnss_gpio_name_str)(__kf_p0);
}

const char * __kabi_wrap_icnss2_icnss_gpio_output_str(int __kf_p0) {
    return (icnss_gpio_output_str)(__kf_p0);
}

const char * __kabi_wrap_icnss2_icnss_gpio_type_str(int __kf_p0) {
    return (icnss_gpio_type_str)(__kf_p0);
}

int __kabi_wrap_icnss2_icnss_timer_delete(struct timer_list * __kf_p0) {
    return (icnss_timer_delete)(__kf_p0);
}

int __kabi_wrap_icnss2_ida_alloc_max(struct ida * __kf_p0, unsigned int __kf_p1, gfp_t __kf_p2) {
    return (ida_alloc_max)(__kf_p0, __kf_p1, __kf_p2);
}

u32 __kabi_wrap_icnss2_ioread32(const volatile void * __kf_p0) {
    return (ioread32)(__kf_p0);
}

void __kabi_wrap_icnss2_list_add(struct list_head * __kf_p0, struct list_head * __kf_p1) {
    (list_add)(__kf_p0, __kf_p1);
}

void __kabi_wrap_icnss2_list_add_tail(struct list_head * __kf_p0, struct list_head * __kf_p1) {
    (list_add_tail)(__kf_p0, __kf_p1);
}

void __kabi_wrap_icnss2_list_del(struct list_head * __kf_p0) {
    (list_del)(__kf_p0);
}

int __kabi_wrap_icnss2_list_empty(const struct list_head * __kf_p0) {
    return (list_empty)(__kf_p0);
}

int __kabi_wrap_icnss2_list_is_head(const struct list_head * __kf_p0, const struct list_head * __kf_p1) {
    return (list_is_head)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_icnss2_mem_alloc_profiling_enabled(void) {
    return (mem_alloc_profiling_enabled)();
}

unsigned long __kabi_wrap_icnss2_msecs_to_jiffies(const unsigned int __kf_p0) {
    return (msecs_to_jiffies)(__kf_p0);
}

int __kabi_wrap_icnss2_notifier_from_errno(int __kf_p0) {
    return (notifier_from_errno)(__kf_p0);
}

int __kabi_wrap_icnss2_of_fdt_get_ddrtype(void) {
    return (of_fdt_get_ddrtype)();
}

struct device_node * __kabi_wrap_icnss2_of_find_matching_node(struct device_node * __kf_p0, const struct of_device_id * __kf_p1) {
    return (of_find_matching_node)(__kf_p0, __kf_p1);
}

const __be32 * __kabi_wrap_icnss2_of_get_address(struct device_node * __kf_p0, int __kf_p1, u64 * __kf_p2, unsigned int * __kf_p3) {
    return (of_get_address)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_icnss2_of_node_put(struct device_node * __kf_p0) {
    (of_node_put)(__kf_p0);
}

struct device_node * __kabi_wrap_icnss2_of_parse_phandle(const struct device_node * __kf_p0, const char * __kf_p1, int __kf_p2) {
    return (of_parse_phandle)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_icnss2_of_parse_phandle_with_args(const struct device_node * __kf_p0, const char * __kf_p1, const char * __kf_p2, int __kf_p3, struct of_phandle_args * __kf_p4) {
    return (of_parse_phandle_with_args)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

int __kabi_wrap_icnss2_of_property_read_string_index(const struct device_node * __kf_p0, const char * __kf_p1, int __kf_p2, const char ** __kf_p3) {
    return (of_property_read_string_index)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

int __kabi_wrap_icnss2_of_property_read_u32(const struct device_node * __kf_p0, const char * __kf_p1, u32 * __kf_p2) {
    return (of_property_read_u32)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_icnss2_of_property_read_u32_array(const struct device_node * __kf_p0, const char * __kf_p1, u32 * __kf_p2, size_t __kf_p3) {
    return (of_property_read_u32_array)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void __kabi_wrap_icnss2_platform_set_drvdata(struct platform_device * __kf_p0, void * __kf_p1) {
    (platform_set_drvdata)(__kf_p0, __kf_p1);
}

int __kabi_wrap_icnss2_pm_request_autosuspend(struct device * __kf_p0) {
    return (pm_request_autosuspend)(__kf_p0);
}

void __kabi_wrap_icnss2_pm_runtime_disable(struct device * __kf_p0) {
    (pm_runtime_disable)(__kf_p0);
}

int __kabi_wrap_icnss2_pm_runtime_get_sync(struct device * __kf_p0) {
    return (pm_runtime_get_sync)(__kf_p0);
}

int __kabi_wrap_icnss2_pm_runtime_put_sync(struct device * __kf_p0) {
    return (pm_runtime_put_sync)(__kf_p0);
}

int __kabi_wrap_icnss2_pm_runtime_set_active(struct device * __kf_p0) {
    return (pm_runtime_set_active)(__kf_p0);
}

int __kabi_wrap_icnss2_preempt_count(void) {
    return (preempt_count)();
}

bool __kabi_wrap_icnss2_queue_work(struct workqueue_struct * __kf_p0, struct work_struct * __kf_p1) {
    return (queue_work)(__kf_p0, __kf_p1);
}

int __kabi_wrap_icnss2_register_trace_android_vh_rproc_recovery_set(void (*__kf_p0)(void *, struct rproc *), void * __kf_p1) {
    return (register_trace_android_vh_rproc_recovery_set)(__kf_p0, __kf_p1);
}

void __kabi_wrap_icnss2_reinit_completion(struct completion * __kf_p0) {
    (reinit_completion)(__kf_p0);
}

int __kabi_wrap_icnss2_request_irq(unsigned int __kf_p0, enum irqreturn (*__kf_p1)(int, void *), unsigned long __kf_p2, const char * __kf_p3, void * __kf_p4) {
    return (request_irq)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4);
}

resource_size_t __kabi_wrap_icnss2_resource_size(const struct resource * __kf_p0) {
    return (resource_size)(__kf_p0);
}

bool __kabi_wrap_icnss2_schedule_work(struct work_struct * __kf_p0) {
    return (schedule_work)(__kf_p0);
}

void __kabi_wrap_icnss2_set_bit(long __kf_p0, volatile unsigned long * __kf_p1) {
    (set_bit)(__kf_p0, __kf_p1);
}

void __kabi_wrap_icnss2_spin_unlock_irqrestore(spinlock_t * __kf_p0, unsigned long __kf_p1) {
    (spin_unlock_irqrestore)(__kf_p0, __kf_p1);
}

raw_spinlock_t * __kabi_wrap_icnss2_spinlock_check(spinlock_t * __kf_p0) {
    return (spinlock_check)(__kf_p0);
}

int __kabi_wrap_icnss2_sysfs_create_file(struct kobject * __kf_p0, const struct attribute * __kf_p1) {
    return (sysfs_create_file)(__kf_p0, __kf_p1);
}

bool __kabi_wrap_icnss2_test_and_clear_bit(long __kf_p0, volatile unsigned long * __kf_p1) {
    return (test_and_clear_bit)(__kf_p0, __kf_p1);
}

int __kabi_wrap_icnss2_unregister_trace_android_vh_rproc_recovery_set(void (*__kf_p0)(void *, struct rproc *), void * __kf_p1) {
    return (unregister_trace_android_vh_rproc_recovery_set)(__kf_p0, __kf_p1);
}

void __kabi_wrap_icnss2_t0_init_completion(struct completion * __kf_p0) {
    (init_completion)(__kf_p0);
}

void __kabi_asm_icnss2_main_1(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"icnss2/main.c\"; .popsection; .long 14472b - .; .short 223; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_icnss2_main_2(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"icnss2/main.c\"; .popsection; .long 14472b - .; .short 841; .short 0; .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_icnss2_main_3(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"icnss2/main.c\"; .popsection; .long 14472b - .; .short 1119; .short 0; .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_icnss2_main_4(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"icnss2/main.c\"; .popsection; .long 14472b - .; .short 1206; .short 0; .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_icnss2_main_5(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"icnss2/main.c\"; .popsection; .long 14472b - .; .short 1303; .short 0; .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_icnss2_main_6(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"icnss2/main.c\"; .popsection; .long 14472b - .; .short 1540; .short 0; .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_icnss2_main_7(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"icnss2/main.c\"; .popsection; .long 14472b - .; .short 2059; .short 0; .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_icnss2_main_8(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"icnss2/main.c\"; .popsection; .long 14472b - .; .short 2570; .short 0; .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_icnss2_main_9(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"icnss2/main.c\"; .popsection; .long 14472b - .; .short 2599; .short 0; .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_icnss2_main_10(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"icnss2/main.c\"; .popsection; .long 14472b - .; .short 3115; .short 0; .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_icnss2_main_11(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"icnss2/main.c\"; .popsection; .long 14472b - .; .short 5759; .short (1 << 0)|(((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_icnss2_main_12(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"icnss2/main.c\"; .popsection; .long 14472b - .; .short 7100; .short 0; .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

/* TU main | 80 static-inline wrappers | 12 asm helpers | tracepoints=false */
