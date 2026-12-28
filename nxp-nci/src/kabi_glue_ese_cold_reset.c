/* Auto-generated per-TU Layer-2 Kernel ABI C glue: nxp_nci::ese_cold_reset */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/slab.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/gpio.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735/include/linux/uaccess.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/nxp/opensource/driver/nfc/common.h"

void * __kabi_wrap_nxp_nci__kzalloc_noprof(size_t __kf_p0, gfp_t __kf_p1, kmalloc_token_t __kf_p2) {
    return (_kzalloc_noprof)(__kf_p0, __kf_p1, __kf_p2);
}

unsigned long __kabi_wrap_nxp_nci_copy_from_user(void * __kf_p0, const void * __kf_p1, unsigned long __kf_p2) {
    return (copy_from_user)(__kf_p0, __kf_p1, __kf_p2);
}

int __kabi_wrap_nxp_nci_copy_struct_from_user(void * __kf_p0, size_t __kf_p1, const void * __kf_p2, size_t __kf_p3) {
    return (copy_struct_from_user)(__kf_p0, __kf_p1, __kf_p2, __kf_p3);
}

int __kabi_wrap_nxp_nci_gpio_get_value(unsigned int __kf_p0) {
    return (gpio_get_value)(__kf_p0);
}

int __kabi_wrap_nxp_nci_i2c_master_recv(const struct i2c_client * __kf_p0, char * __kf_p1, int __kf_p2) {
    return (i2c_master_recv)(__kf_p0, __kf_p1, __kf_p2);
}

bool __kabi_wrap_nxp_nci_mem_alloc_profiling_enabled(void) {
    return (mem_alloc_profiling_enabled)();
}

/* TU ese_cold_reset | 6 static-inline wrappers | 0 asm helpers | tracepoints=false */
