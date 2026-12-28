/* Auto-generated per-TU Layer-2 Kernel ABI C glue: ipclite::ipclite */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/irq.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/interrupt.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/irqdomain.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/platform_device.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/of_address.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/of_irq.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/hwspinlock.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/synx-kernel/msm/synx/ipclite_client.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/synx-kernel/msm/synx/ipclite.h"

void __kabi_wrap_ipclite___mutex_init(struct mutex * __kf_p0, const char * __kf_p1, struct lock_class_key * __kf_p2) {
    (__mutex_init)(__kf_p0, __kf_p1, __kf_p2);
}

void * __kabi_wrap_ipclite__kmalloc_array_noprof(size_t __kf_p0, size_t __kf_p1, gfp_t __kf_p2, kmalloc_token_t __kf_p3) {
    return (_kmalloc_array_noprof)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

void * __kabi_wrap_ipclite__kzalloc_noprof(size_t __kf_p0, gfp_t __kf_p1, kmalloc_token_t __kf_p2) {
    return (_kzalloc_noprof)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_ipclite_atomic_fetch_add(int __kf_p0, atomic_t * __kf_p1) {
    return (atomic_fetch_add)(__kf_p0, __kf_p1);
}

int __kabi_wrap_ipclite_atomic_fetch_and(int __kf_p0, atomic_t * __kf_p1) {
    return (atomic_fetch_and)(__kf_p0, __kf_p1);
}

int __kabi_wrap_ipclite_atomic_fetch_or(int __kf_p0, atomic_t * __kf_p1) {
    return (atomic_fetch_or)(__kf_p0, __kf_p1);
}

int __kabi_wrap_ipclite_atomic_fetch_sub(int __kf_p0, atomic_t * __kf_p1) {
    return (atomic_fetch_sub)(__kf_p0, __kf_p1);
}

int __kabi_wrap_ipclite_atomic_read(const atomic_t * __kf_p0) {
    return (atomic_read)(__kf_p0);
}

void __kabi_wrap_ipclite_atomic_set(atomic_t * __kf_p0, int __kf_p1) {
    (atomic_set)(__kf_p0, __kf_p1);
}

const char * __kabi_wrap_ipclite_dev_name(const struct device * __kf_p0) {
    return (dev_name)(__kf_p0);
}

void * __kabi_wrap_ipclite_devm_kzalloc(struct device * __kf_p0, size_t __kf_p1, gfp_t __kf_p2) {
    return (devm_kzalloc)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_ipclite_devm_request_irq(struct device * __kf_p0, unsigned int __kf_p1, enum irqreturn (*__kf_p2)(int, void *), unsigned long __kf_p3, const char * __kf_p4, void * __kf_p5) {
    return (devm_request_irq)(__kf_p0, __kf_p1, __kf_p2, __kf_p3, __kf_p4, __kf_p5);
}

int __kabi_wrap_ipclite_hwspin_lock_timeout_irqsave(struct hwspinlock * __kf_p0, unsigned int __kf_p1, unsigned long * __kf_p2) {
    return (hwspin_lock_timeout_irqsave)(__kf_p0, __kf_p1, __kf_p2);
}

void __kabi_wrap_ipclite_hwspin_unlock_irqrestore(struct hwspinlock * __kf_p0, unsigned long * __kf_p1) {
    (hwspin_unlock_irqrestore)(__kf_p0, __kf_p1);
}

void __kabi_wrap_ipclite_hwspin_unlock_raw(struct hwspinlock * __kf_p0) {
    (hwspin_unlock_raw)(__kf_p0);
}

bool __kabi_wrap_ipclite_mem_alloc_profiling_enabled(void) {
    return (mem_alloc_profiling_enabled)();
}

void __kabi_wrap_ipclite_of_node_put(struct device_node * __kf_p0) {
    (of_node_put)(__kf_p0);
}

struct device_node * __kabi_wrap_ipclite_of_parse_phandle(const struct device_node * __kf_p0, const char * __kf_p1, int __kf_p2) {
    return (of_parse_phandle)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_ipclite_of_property_read_u32(const struct device_node * __kf_p0, const char * __kf_p1, u32 * __kf_p2) {
    return (of_property_read_u32)(__kf_p0, __kf_p1, __kf_p2);
}

resource_size_t __kabi_wrap_ipclite_resource_size(const struct resource * __kf_p0) {
    return (resource_size)(__kf_p0);
}

void __kabi_wrap_ipclite_spin_unlock_irqrestore(spinlock_t * __kf_p0, unsigned long __kf_p1) {
    (spin_unlock_irqrestore)(__kf_p0, __kf_p1);
}

raw_spinlock_t * __kabi_wrap_ipclite_spinlock_check(spinlock_t * __kf_p0) {
    return (spinlock_check)(__kf_p0);
}

int __kabi_wrap_ipclite_sysfs_create_file(struct kobject * __kf_p0, const struct attribute * __kf_p1) {
    return (sysfs_create_file)(__kf_p0, __kf_p1);
}

void __kabi_asm_ipclite_ipclite_1(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"msm/synx/ipclite.c\"; .popsection; .long 14472b - .; .short 215; .short 0; .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_ipclite_ipclite_2(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"msm/synx/ipclite.c\"; .popsection; .long 14472b - .; .short 223; .short 0; .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_ipclite_ipclite_3(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"msm/synx/ipclite.c\"; .popsection; .long 14472b - .; .short 231; .short 0; .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_ipclite_ipclite_4(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"msm/synx/ipclite.c\"; .popsection; .long 14472b - .; .short 243; .short 0; .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_ipclite_ipclite_5(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"msm/synx/ipclite.c\"; .popsection; .long 14472b - .; .short 257; .short 0; .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_ipclite_ipclite_6(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"msm/synx/ipclite.c\"; .popsection; .long 14472b - .; .short 273; .short 0; .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_ipclite_ipclite_7(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"msm/synx/ipclite.c\"; .popsection; .long 14472b - .; .short 289; .short 0; .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_ipclite_ipclite_8(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"msm/synx/ipclite.c\"; .popsection; .long 14472b - .; .short 305; .short 0; .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_ipclite_ipclite_9(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"msm/synx/ipclite.c\"; .popsection; .long 14472b - .; .short 321; .short 0; .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_ipclite_ipclite_10(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"msm/synx/ipclite.c\"; .popsection; .long 14472b - .; .short 337; .short 0; .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_ipclite_ipclite_11(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"msm/synx/ipclite.c\"; .popsection; .long 14472b - .; .short 365; .short (1 << 0)|((1 << 1) | ((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_ipclite_ipclite_12(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"msm/synx/ipclite.c\"; .popsection; .long 14472b - .; .short 381; .short (1 << 0)|((1 << 1) | ((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_ipclite_ipclite_13(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"msm/synx/ipclite.c\"; .popsection; .long 14472b - .; .short 444; .short (1 << 0)|((1 << 1) | ((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_ipclite_ipclite_14(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"msm/synx/ipclite.c\"; .popsection; .long 14472b - .; .short 456; .short (1 << 0)|((1 << 1) | ((9) << 8)); .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

void __kabi_asm_ipclite_ipclite_15(void) {
    __asm__ volatile(".pushsection __bug_table,\"aw\"; .align 2; 14470: .long 14471f - .; .pushsection .rodata.str,\"aMS\",@progbits,1; 14472: .string \"msm/synx/ipclite.c\"; .popsection; .long 14472b - .; .short 1823; .short 0; .align 2; .popsection; 14471: brk 0x800" :  :  : );
}

/* TU ipclite | 23 static-inline wrappers | 15 asm helpers | tracepoints=false */
