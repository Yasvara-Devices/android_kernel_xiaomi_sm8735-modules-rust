/* Auto-generated per-TU Layer-2 Kernel ABI C glue: rmnet_core::rmnet_module */
/* Compiled with exact originating TU .o.cmd flags + -flto=thin */
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/rmnet_module.h"
#include "/home/ireddragonicy/Data/projects/onyx/los_workspace/src/kernel/xiaomi/sm8735-modules/qcom/opensource/datarmnet/core/rmnet_hook.h"

bool __kabi_wrap_rmnet_core_kasan_check_write(const volatile void * __kf_p0, unsigned int __kf_p1) {
    return (kasan_check_write)(__kf_p0, __kf_p1);
}

void __kabi_asm_rmnet_core_rmnet_module_4(void * *__kf_out0, unsigned long long __kf_in0) {
    __asm__ volatile("stlr %x1, %0" : "=Q"(*__kf_out0) : "rZ"(__kf_in0) : "memory");
}

void __kabi_asm_rmnet_core_rmnet_module_5(void * *__kf_out0, unsigned long long __kf_in0) {
    __asm__ volatile("stlr %x1, %0" : "=Q"(*__kf_out0) : "rZ"(__kf_in0) : "memory");
}

/* TU rmnet_module | 1 static-inline wrappers | 2 asm helpers | tracepoints=false */
